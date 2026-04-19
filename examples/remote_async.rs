//! 远程异步调用示例
//!
//! 使用异步 TCP socket 进行远程调用（非阻塞 IO）。
//! 核心要点：Calculator 逻辑完全不变，只是被包装在异步 TCP 服务器中。
//! 与 remote_sync 对比，可以看到相同的业务逻辑在不同 IO 模型下的复用。
//!
//! **关于编解码**：
//! 序列化/反序列化是 IO 层的责任，不属于核心协议层。
//! 这里使用 bincode 作为默认编解码实现（来自 codec 模块）。

use std::env;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use what_is_sansio::{Calculator, Request, Response};
use what_is_sansio::{decode_request, decode_response, encode_request, encode_response};

const ADDR: &str = "127.0.0.1:8081";

async fn run_server() {
    println!("=== 远程异步调用示例 - 服务端 ===\n");

    let listener = TcpListener::bind(ADDR).await.expect("无法绑定地址");
    println!("服务端监听: {}", ADDR);

    loop {
        let (mut stream, addr) = listener.accept().await.unwrap();
        println!("\n[服务端] 新连接: {}", addr);

        // 在实际项目中，这里应该 spawn 一个新任务来处理连接
        // 为了简化示例，我们在同一个任务中处理
        tokio::spawn(async move {
            // 使用内部作用域来处理 Calculator
            // 注意：这里需要重新创建或移动 Calculator
            let mut calc = Calculator::new();

            loop {
                // 读取请求长度（前4字节）
                let mut len_buf = [0u8; 4];
                match stream.read_exact(&mut len_buf).await {
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                        println!("[服务端] 客户端断开连接");
                        break;
                    }
                    Err(e) => {
                        eprintln!("[服务端] 读取错误: {}", e);
                        break;
                    }
                }
                let len = u32::from_be_bytes(len_buf) as usize;

                // 读取请求数据
                let mut req_buf = vec![0u8; len];
                if stream.read_exact(&mut req_buf).await.is_err() {
                    break;
                }

                // 解码请求 - 这是 sans-IO 的关键：
                // 协议层不需要知道数据是如何传输的，也不关心同步/异步或序列化格式
                let request = match decode_request(&req_buf) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("[服务端] 解码失败: {}", e);
                        continue;
                    }
                };

                println!("[服务端] 收到请求: {:?}", request);

                // 处理请求 - 核心逻辑与本地调用、同步网络调用完全相同！
                // 这就是 sans-IO 的威力：业务逻辑与 IO 解耦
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
                if stream.write_all(&len_buf).await.is_err() {
                    break;
                }
                if stream.write_all(&resp_buf).await.is_err() {
                    break;
                }
            }
        });
    }
}

async fn run_client() {
    println!("=== 远程异步调用示例 - 客户端 ===\n");

    // 等待服务端启动
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let mut stream = TcpStream::connect(ADDR).await.expect("无法连接服务端");
    println!("已连接到服务端: {}\n", ADDR);

    let operations = vec![
        ("加法", Request::Add(2000, 1000)),
        ("减法", Request::Sub(2000, 1000)),
        ("乘法", Request::Mul(2000, 1000)),
        ("除法", Request::Div(2000, 1000)),
        ("除零错误", Request::Div(2000, 0)),
    ];

    for (name, request) in operations {
        println!("[客户端] 发送 {}: {:?}", name, request);

        // 编码请求
        let req_buf = encode_request(&request).expect("编码失败");
        let len_buf = (req_buf.len() as u32).to_be_bytes();

        // 发送请求
        stream.write_all(&len_buf).await.unwrap();
        stream.write_all(&req_buf).await.unwrap();

        // 读取响应长度
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).await.unwrap();
        let len = u32::from_be_bytes(len_buf) as usize;

        // 读取响应数据
        let mut resp_buf = vec![0u8; len];
        stream.read_exact(&mut resp_buf).await.unwrap();

        // 解码响应
        let response: Response = decode_response(&resp_buf).expect("解码失败");
        println!("[客户端] 收到响应: {:?}\n", response);

        // 小延迟，让输出更清晰
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }

    println!("=== 总结 ===");
    println!("- Calculator 逻辑与异步 IO 完全解耦");
    println!("- 序列化格式由 IO 层决定（这里使用 bincode）");
    println!("- 可轻松从同步切换到异步（对比 remote_sync）");
    println!("- 可轻松切换到其他序列化格式（见 codec 模块的文本协议示例）");
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("server") => run_server().await,
        Some("client") => run_client().await,
        _ => {
            eprintln!("用法:");
            eprintln!("  {} server  - 启动服务端", args[0]);
            eprintln!("  {} client  - 启动客户端", args[0]);
            std::process::exit(1);
        }
    }
}
