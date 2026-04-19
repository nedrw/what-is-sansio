//! Sans-IO 示例项目
//!
//! 这个项目展示 sans-IO 设计思想的核心概念：
//! 将业务逻辑（协议）与 IO 操作完全分离。

// ============================================================================
// 核心协议层（sans-IO）
// ============================================================================

pub mod protocol;

// 重新导出核心类型，方便使用
pub use protocol::{Calculator, Error, Request, Response};

// ============================================================================
// IO 层辅助工具（不属于核心）
// ============================================================================

pub mod codec;

// 重新导出常用编解码函数
pub use codec::{
    decode_request, decode_response, encode_request, encode_response,
    decode_request_with_len, decode_response_with_len,
    encode_request_with_len, encode_response_with_len,
    CodecError,
};

// 文本协议编解码（可选）
pub use codec::{
    decode_request_text, decode_response_text,
    encode_request_text, encode_response_text,
};
