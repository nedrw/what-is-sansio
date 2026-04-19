//! 远程同步调用示例
//!
//! 使用 TCP socket 进行远程调用（阻塞 IO）。
//! 核心要点：Calculator 逻辑完全不变，只是被包装在 TCP 服务器中。
//!
//! **关于编解码**：
//! 序列化/反序列化是 IO 层的责任，不属于核心协议层。
//! 这里使用 bincode 作为默认编解码实现（来自 codec 模块）。

use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use what_is_sansio::{Calculator, Request, Response};
use what_is_sansio::{decode_request, decode_response, encode_request, encode_response};

const ADDR: &str = "127.0.0.1:8080";

fn run_server() {
    println!("=== 远程同步调用示例 - 服务端 ===\n");

    let listener = TcpListener::bind(ADDR).expect("无法绑定地址");
    println!("服务端监听: {}", ADDR);

    let mut calc = Calculator::new();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("\n[服务端] 新连接: {}", stream.peer_addr().unwrap());

                // 处理同一连接上的多个请求
                loop {
                    // 读取请求长度（前4字节）
                    let mut len_buf = [0u8; 4];
                    if stream.read_exact(&mut len_buf).is_err() {
                        println!("[服务端] 客户端断开连接");
                        break;
                    }
                    let len = u32::from_be_bytes(len_buf) as usize;

                    // 读取请求数据
                    let mut req_buf = vec![0u8; len];
                    if stream.read_exact(&mut req_buf).is_err() {
                        break;
                    }

                    // 解码请求 - 这是 sans-IO 的关键：
                    // 协议层不需要知道数据是如何传输的，也不关心序列化格式
                    let request = match decode_request(&req_buf) {
                        Ok(r) => r,
                        Err(e) => {
                            eprintln!("[服务端] 解码失败: {}", e);
                            continue;
                        }
                    };

                    println!("[服务端] 收到请求: {:?}", request);

                    // 处理请求 - 核心逻辑与本地调用完全相同！
                    let response = calc.process(request);
                    println!("[服务端] 发送响应: {:?}", response);

                    // 编码并发送响应
                    let resp_buf = match encode_response(&response) {
                        Ok(buf) => buf,
                        Err(e) => {
                            eprintln!("[服务端] 编码失败: {}", e);
                            break;
                        }
                    };
                    let len_buf = (resp_buf.len() as u32).to_be_bytes();
                    if stream.write_all(&len_buf).is_err() {
                        break;
                    }
                    if stream.write_all(&resp_buf).is_err() {
                        break;
                    }
                }
            }
            Err(e) => eprintln!("[服务端] 连接错误: {}", e),
        }
    }
}

fn run_client() {
    println!("=== 远程同步调用示例 - 客户端 ===\n");

    // 等待服务端启动
    std::thread::sleep(std::time::Duration::from_millis(100));

    let mut stream = TcpStream::connect(ADDR).expect("无法连接服务端");
    println!("已连接到服务端: {}\n", ADDR);

    let operations = vec![
        ("加法", Request::Add(1000, 500)),
        ("减法", Request::Sub(1000, 500)),
        ("乘法", Request::Mul(1000, 500)),
        ("除法", Request::Div(1000, 500)),
        ("除零错误", Request::Div(1000, 0)),
    ];

    for (name, request) in operations {
        println!("[客户端] 发送 {}: {:?}", name, request);

        // 编码请求
        let req_buf = encode_request(&request).expect("编码失败");
        let len_buf = (req_buf.len() as u32).to_be_bytes();

        // 发送请求
        stream.write_all(&len_buf).unwrap();
        stream.write_all(&req_buf).unwrap();

        // 读取响应长度
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).unwrap();
        let len = u32::from_be_bytes(len_buf) as usize;

        // 读取响应数据
        let mut resp_buf = vec![0u8; len];
        stream.read_exact(&mut resp_buf).unwrap();

        // 解码响应
        let response: Response = decode_response(&resp_buf).expect("解码失败");
        println!("[客户端] 收到响应: {:?}\n", response);
    }

    println!("=== 总结 ===");
    println!("- Calculator 逻辑与服务端/客户端完全分离");
    println!("- 网络传输细节对业务逻辑透明");
    println!("- 序列化格式由 IO 层决定（这里使用 bincode）");
    println!("- 可轻松切换到异步网络或其他序列化格式");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("server") => run_server(),
        Some("client") => run_client(),
        _ => {
            eprintln!("用法:");
            eprintln!("  {} server  - 启动服务端", args[0]);
            eprintln!("  {} client  - 启动客户端", args[0]);
            std::process::exit(1);
        }
    }
}
