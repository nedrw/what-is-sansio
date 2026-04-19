//! 编解码模块 - IO 层辅助工具
//!
//! **重要说明**：这个模块不属于 sans-IO 协议核心，而是 IO 层的一部分。
//!
//! ## 为什么序列化不在 protocol.rs 中？
//!
//! Sans-IO 的核心原则是：业务逻辑层不应该依赖任何具体的实现细节。
//! 序列化格式（JSON、bincode、protobuf、自定义文本协议等）是实现细节，
//! 应该由 IO 层决定，而不是由协议层硬编码。
//!
//! ## 使用方式
//!
//! 这个模块提供了一个默认的编解码实现（使用 bincode），你可以：
//! 1. 直接使用这个默认实现（适合快速开发）
//! 2. 创建自己的编解码实现（适合需要特定格式的场景）
//! 3. 使用完全不同的序列化库（如 serde_json、protobuf 等）
//!
//! ## 示例：自定义编解码
//!
//! ```rust,ignore
//! // 自定义文本协议编解码
//! pub fn encode_request_text(request: &Request) -> Vec<u8> {
//!     match request {
//!         Request::Add(a, b) => format!("ADD:{}:{}\n", a, b).into_bytes(),
//!         Request::Sub(a, b) => format!("SUB:{}:{}\n", a, b).into_bytes(),
//!         // ...
//!     }
//! }
//!
//! pub fn decode_request_text(data: &[u8]) -> Result<Request, Error> {
//!     let text = std::str::from_utf8(data)?;
//!     // 解析文本格式...
//! }
//! ```

use bincode;
// Serialize 和 Deserialize 由 protocol 模块的类型提供，这里不需要重新导入
use std::io;

use crate::protocol::{Error, Request, Response};

/// 编解码错误类型
#[derive(Debug)]
pub enum CodecError {
    /// 序列化错误
    Serialize(String),
    /// 反序列化错误
    Deserialize(String),
    /// IO 错误
    Io(io::Error),
    /// 数据不完整
    Incomplete,
}

impl From<bincode::Error> for CodecError {
    fn from(err: bincode::Error) -> Self {
        CodecError::Deserialize(err.to_string())
    }
}

impl From<io::Error> for CodecError {
    fn from(err: io::Error) -> Self {
        CodecError::Io(err)
    }
}

impl std::fmt::Display for CodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CodecError::Serialize(msg) => write!(f, "序列化错误: {}", msg),
            CodecError::Deserialize(msg) => write!(f, "反序列化错误: {}", msg),
            CodecError::Io(err) => write!(f, "IO 错误: {}", err),
            CodecError::Incomplete => write!(f, "数据不完整"),
        }
    }
}

impl std::error::Error for CodecError {}

// ============================================================================
// 默认编解码实现（使用 bincode）
// ============================================================================

/// 编码请求（默认使用 bincode）
///
/// 这是默认实现，你可以根据需要选择其他格式：
/// - JSON: `serde_json::to_vec(request)`
/// - 文本协议: 自定义格式，如 "ADD:10,5\n"
/// - protobuf: 使用 prost 或 protobuf 库
pub fn encode_request(request: &Request) -> Result<Vec<u8>, CodecError> {
    bincode::serialize(request).map_err(|e| CodecError::Serialize(e.to_string()))
}

/// 解码请求（默认使用 bincode）
pub fn decode_request(data: &[u8]) -> Result<Request, CodecError> {
    bincode::deserialize(data).map_err(CodecError::from)
}

/// 编码响应（默认使用 bincode）
pub fn encode_response(response: &Response) -> Result<Vec<u8>, CodecError> {
    bincode::serialize(response).map_err(|e| CodecError::Serialize(e.to_string()))
}

/// 解码响应（默认使用 bincode）
pub fn decode_response(data: &[u8]) -> Result<Response, CodecError> {
    bincode::deserialize(data).map_err(CodecError::from)
}

// ============================================================================
// 带长度前缀的编解码（用于网络传输）
// ============================================================================

/// 编码请求并添加长度前缀（用于网络传输）
///
/// 格式: [4字节长度][请求数据]
pub fn encode_request_with_len(request: &Request) -> Result<Vec<u8>, CodecError> {
    let data = encode_request(request)?;
    let len = data.len() as u32;
    let mut result = len.to_be_bytes().to_vec();
    result.extend(data);
    Ok(result)
}

/// 从带长度前缀的数据中解码请求
///
/// 返回：(请求, 已消耗的字节数)
pub fn decode_request_with_len(data: &[u8]) -> Result<(Request, usize), CodecError> {
    if data.len() < 4 {
        return Err(CodecError::Incomplete);
    }

    let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
    if data.len() < 4 + len {
        return Err(CodecError::Incomplete);
    }

    let request = decode_request(&data[4..4 + len])?;
    Ok((request, 4 + len))
}

/// 编码响应并添加长度前缀（用于网络传输）
pub fn encode_response_with_len(response: &Response) -> Result<Vec<u8>, CodecError> {
    let data = encode_response(response)?;
    let len = data.len() as u32;
    let mut result = len.to_be_bytes().to_vec();
    result.extend(data);
    Ok(result)
}

/// 从带长度前缀的数据中解码响应
pub fn decode_response_with_len(data: &[u8]) -> Result<(Response, usize), CodecError> {
    if data.len() < 4 {
        return Err(CodecError::Incomplete);
    }

    let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
    if data.len() < 4 + len {
        return Err(CodecError::Incomplete);
    }

    let response = decode_response(&data[4..4 + len])?;
    Ok((response, 4 + len))
}

// ============================================================================
// 简单文本协议编解码（作为替代方案的示例）
// ============================================================================

/// 文本协议编码请求
///
/// 格式示例：
/// - ADD:10,5\n
/// - SUB:100,50\n
/// - MUL:3,4\n
/// - DIV:10,2\n
pub fn encode_request_text(request: &Request) -> Vec<u8> {
    let text = match request {
        Request::Add(a, b) => format!("ADD:{},{}\n", a, b),
        Request::Sub(a, b) => format!("SUB:{},{}\n", a, b),
        Request::Mul(a, b) => format!("MUL:{},{}\n", a, b),
        Request::Div(a, b) => format!("DIV:{},{}\n", a, b),
    };
    text.into_bytes()
}

/// 文本协议解码请求
///
/// 从文本格式解码请求，格式如 "ADD:10,5\n"
pub fn decode_request_text(data: &[u8]) -> Result<Request, CodecError> {
    let text = std::str::from_utf8(data)
        .map_err(|e| CodecError::Deserialize(e.to_string()))?;

    let text = text.trim();
    let parts: Vec<&str> = text.splitn(2, ':').collect();

    if parts.len() != 2 {
        return Err(CodecError::Deserialize("无效格式".into()));
    }

    let op = parts[0];
    let nums: Vec<&str> = parts[1].split(',').collect();

    if nums.len() != 2 {
        return Err(CodecError::Deserialize("参数数量错误".into()));
    }

    let a = nums[0].parse::<i64>()
        .map_err(|e| CodecError::Deserialize(e.to_string()))?;
    let b = nums[1].parse::<i64>()
        .map_err(|e| CodecError::Deserialize(e.to_string()))?;

    match op {
        "ADD" => Ok(Request::Add(a, b)),
        "SUB" => Ok(Request::Sub(a, b)),
        "MUL" => Ok(Request::Mul(a, b)),
        "DIV" => Ok(Request::Div(a, b)),
        _ => Err(CodecError::Deserialize(format!("未知操作: {}", op))),
    }
}

/// 文本协议编码响应
///
/// 格式：
/// - 成功: OK:15\n
/// - 错误: ERR:DivisionByZero\n
pub fn encode_response_text(response: &Response) -> Vec<u8> {
    let text = match response {
        Ok(value) => format!("OK:{}\n", value),
        Err(Error::DivisionByZero) => "ERR:DivisionByZero\n".to_string(),
        Err(Error::InvalidRequest(msg)) => format!("ERR:{}\n", msg),
    };
    text.into_bytes()
}

/// 文本协议解码响应
pub fn decode_response_text(data: &[u8]) -> Result<Response, CodecError> {
    let text = std::str::from_utf8(data)
        .map_err(|e| CodecError::Deserialize(e.to_string()))?;

    let text = text.trim();

    if text.starts_with("OK:") {
        let value = text[3..].parse::<i64>()
            .map_err(|e| CodecError::Deserialize(e.to_string()))?;
        Ok(Ok(value))
    } else if text.starts_with("ERR:") {
        let err_type = &text[4..];
        match err_type {
            "DivisionByZero" => Ok(Err(Error::DivisionByZero)),
                       other => Err(CodecError::Deserialize(format!("未知错误类型: {}", other))),
        }
    } else {
        Err(CodecError::Deserialize("无效响应格式".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Calculator, Error};

    #[test]
    fn test_bincode_roundtrip() {
        let request = Request::Add(10, 5);
        let encoded = encode_request(&request).unwrap();
        let decoded = decode_request(&encoded).unwrap();
        assert_eq!(decoded, request);

        let response: Response = Ok(15);
        let encoded = encode_response(&response).unwrap();
        let decoded = decode_response(&encoded).unwrap();
        assert_eq!(decoded, response);
    }

    #[test]
    fn test_bincode_with_len_roundtrip() {
        let request = Request::Mul(6, 7);
        let encoded = encode_request_with_len(&request).unwrap();
        let (decoded, consumed) = decode_request_with_len(&encoded).unwrap();
        assert_eq!(decoded, request);
        assert_eq!(consumed, encoded.len());
    }

    #[test]
    fn test_text_roundtrip() {
        let request = Request::Add(100, 50);
        let encoded = encode_request_text(&request);
        let decoded = decode_request_text(&encoded).unwrap();
        assert_eq!(decoded, request);

        let response: Response = Ok(150);
        let encoded = encode_response_text(&response);
        let decoded = decode_response_text(&encoded).unwrap();
        assert_eq!(decoded, response);

        let error_response: Response = Err(Error::DivisionByZero);
        let encoded = encode_response_text(&error_response);
        let decoded = decode_response_text(&encoded).unwrap();
        assert_eq!(decoded, error_response);
    }

    #[test]
    fn test_text_protocol_example() {
        // 演示文本协议的完整流程
        let mut calc = Calculator::new();

        // 编码请求（文本格式）
        let request_bytes = encode_request_text(&Request::Add(10, 5));
        assert_eq!(&request_bytes, b"ADD:10,5\n");

        // 解码请求
        let request = decode_request_text(&request_bytes).unwrap();

        // 处理请求（核心逻辑）
        let response = calc.process(request);

        // 编码响应（文本格式）
        let response_bytes = encode_response_text(&response);
        assert_eq!(&response_bytes, b"OK:15\n");

        // 解码响应
        let decoded_response = decode_response_text(&response_bytes).unwrap();
        assert_eq!(decoded_response, Ok(15));
    }

    #[test]
    fn test_incomplete_data() {
        let data = [0, 0, 0, 5]; // 只有长度前缀，没有数据
        let result = decode_request_with_len(&data);
        assert!(matches!(result, Err(CodecError::Incomplete)));

        let data = [0, 0]; // 长度前缀都不完整
        let result = decode_request_with_len(&data);
        assert!(matches!(result, Err(CodecError::Incomplete)));
    }
}
