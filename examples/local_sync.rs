//! 本地同步调用示例
//!
//! 这是最基础的使用方式：直接调用 Calculator，没有任何 IO 层。
//! 展示 sans-IO 的核心价值：业务逻辑可以在完全没有 IO 的环境中运行和测试。

use what_is_sansio::{Calculator, Request};

fn main() {
    println!("=== 本地同步调用示例 ===\n");

    // 创建计算器实例
    let mut calc = Calculator::new();

    // 直接调用 - 就像调用普通函数一样简单
    let operations = vec![
        ("加法", Request::Add(10, 5)),
        ("减法", Request::Sub(10, 5)),
        ("乘法", Request::Mul(10, 5)),
        ("除法", Request::Div(10, 5)),
        ("除零错误", Request::Div(10, 0)),
    ];

    for (name, request) in operations {
        let result = calc.process(request);
        println!("{}: {:?}", name, result);
    }

    println!("\n=== 总结 ===");
    println!("- 无需任何 IO 抽象");
    println!("- 无需异步运行时");
    println!("- 业务逻辑完全独立");
    println!("- 易于测试和理解");
}
