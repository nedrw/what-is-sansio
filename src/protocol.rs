//! Sans-IO 协议层定义
//!
//! 这是 sans-IO 思想的核心：业务逻辑与 IO 完全分离。
//! 这个模块不依赖任何 IO 操作、序列化格式或运行时，只关心协议本身。

use serde::{Deserialize, Serialize};

/// 计算器操作请求
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Request {
    /// 加法: a + b
    Add(i64, i64),
    /// 减法: a - b
    Sub(i64, i64),
    /// 乘法: a * b
    Mul(i64, i64),
    /// 除法: a / b
    Div(i64, i64),
}

/// 计算结果响应
pub type Response = Result<i64, Error>;

/// 错误类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Error {
    /// 除零错误
    DivisionByZero,
    /// 无效请求
    InvalidRequest(String),
}

/// 计算器协议实现
///
/// 这是 sans-IO 的核心示例：
/// - 不关心输入从哪里来（本地调用？网络？文件？）
/// - 不关心输出到哪里去（返回值？网络？日志？）
/// - 不关心数据如何序列化（JSON？bincode？protobuf？）
/// - 只关心业务逻辑本身
#[derive(Debug, Clone, Default)]
pub struct Calculator;

impl Calculator {
    /// 创建新的计算器实例
    pub fn new() -> Self {
        Self
    }

    /// 处理请求，返回响应
    ///
    /// 这是一个纯函数：相同的输入总是产生相同的输出，没有副作用。
    /// 不涉及任何 IO 操作、序列化、网络调用等。
    pub fn process(&mut self, request: Request) -> Response {
        match request {
            Request::Add(a, b) => Ok(a + b),
            Request::Sub(a, b) => Ok(a - b),
            Request::Mul(a, b) => Ok(a * b),
            Request::Div(a, b) => {
                if b == 0 {
                    Err(Error::DivisionByZero)
                } else {
                    Ok(a / b)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let mut calc = Calculator::new();
        assert_eq!(calc.process(Request::Add(2, 3)), Ok(5));
        assert_eq!(calc.process(Request::Add(-1, 1)), Ok(0));
        assert_eq!(calc.process(Request::Add(0, 0)), Ok(0));
    }

    #[test]
    fn test_sub() {
        let mut calc = Calculator::new();
        assert_eq!(calc.process(Request::Sub(10, 3)), Ok(7));
        assert_eq!(calc.process(Request::Sub(3, 10)), Ok(-7));
    }

    #[test]
    fn test_mul() {
        let mut calc = Calculator::new();
        assert_eq!(calc.process(Request::Mul(3, 4)), Ok(12));
        assert_eq!(calc.process(Request::Mul(-2, 3)), Ok(-6));
        assert_eq!(calc.process(Request::Mul(0, 100)), Ok(0));
    }

    #[test]
    fn test_div() {
        let mut calc = Calculator::new();
        assert_eq!(calc.process(Request::Div(10, 2)), Ok(5));
        assert_eq!(calc.process(Request::Div(7, 2)), Ok(3)); // 整数除法
    }

    #[test]
    fn test_division_by_zero() {
        let mut calc = Calculator::new();
        assert_eq!(calc.process(Request::Div(10, 0)), Err(Error::DivisionByZero));
        assert_eq!(calc.process(Request::Div(0, 0)), Err(Error::DivisionByZero));
    }

    #[test]
    fn test_default() {
        let mut calc = Calculator::default();
        let mut calc2 = Calculator::new();
        // 两个实例行为相同
        assert_eq!(calc.process(Request::Add(1, 1)), calc2.process(Request::Add(1, 1)));
    }
}
