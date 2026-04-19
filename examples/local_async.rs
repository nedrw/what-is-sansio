//! 本地异步调用示例
//!
//! 使用异步通道（channel）在任务间传递请求和响应。
//! 核心要点：Calculator 逻辑本身完全不变，只是被放在异步环境中使用。

use what_is_sansio::{Calculator, Request, Response};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    println!("=== 本地异步调用示例 ===\n");

    // 创建请求和响应通道
    let (request_tx, mut request_rx) = mpsc::channel::<Request>(32);
    let (response_tx, mut response_rx) = mpsc::channel::<Response>(32);

    // 启动计算器任务 - 这就是 sans-IO 的魅力：
    // Calculator 本身不关心它是如何被调用的，它只是处理请求
    let calculator_task = tokio::spawn(async move {
        let mut calc = Calculator::new();

        println!("[计算器任务] 已启动，等待请求...\n");

        while let Some(request) = request_rx.recv().await {
            println!("[计算器任务] 收到请求: {:?}", request);
            let response = calc.process(request);
            println!("[计算器任务] 发送响应: {:?}\n", response);

            if response_tx.send(response).await.is_err() {
                break;
            }
        }

        println!("[计算器任务] 关闭");
    });

    // 主任务发送请求
    let operations = vec![
        ("加法", Request::Add(100, 50)),
        ("减法", Request::Sub(100, 50)),
        ("乘法", Request::Mul(100, 50)),
        ("除法", Request::Div(100, 50)),
        ("除零错误", Request::Div(100, 0)),
    ];

    println!("[主任务] 发送请求...\n");

    for (name, request) in operations {
        println!("[主任务] 发送 {}: {:?}", name, request);
        request_tx.send(request).await.unwrap();

        // 等待响应
        let response = response_rx.recv().await.unwrap();
        println!("[主任务] 收到响应: {:?}\n", response);
    }

    // 关闭通道，结束计算器任务
    drop(request_tx);
    calculator_task.await.unwrap();

    println!("=== 总结 ===");
    println!("- Calculator 逻辑完全不变");
    println!("- 异步运行时由调用方提供");
    println!("- 可以轻松组合到任何异步系统中");
    println!("- 测试时可以不用异步，直接调用 process()");
}
