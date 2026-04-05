//! 错误类型定义

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 错误结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Error {
    /// 错误代码
    pub code: ErrorCode,

    /// 错误消息
    pub message: String,

    /// 原始错误 (可选)
    pub source: Option<String>,

    /// 错误上下文
    #[serde(default)]
    pub context: HashMap<String, String>,

    /// 是否可重试
    #[serde(default)]
    pub retryable: bool,
}

/// 错误代码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // 连接错误 (1000-1999)
    ConnectionFailed,
    ConnectionTimeout,
    AuthenticationFailed,
    PoolExhausted,
    TlsError,

    // 查询错误 (2000-2999)
    QueryParseError,
    QueryExecutionError,
    QueryTimeout,
    PermissionDenied,

    // 配置错误 (3000-3999)
    ConfigNotFound,
    ConfigParseError,
    ConfigPermissionDenied,
    KeychainError,

    // UI 错误 (4000-4999)
    RenderError,
    InputError,
}

impl Error {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            source: None,
            context: HashMap::new(),
            retryable: matches!(code, ErrorCode::ConnectionTimeout | ErrorCode::PoolExhausted),
        }
    }

    pub fn with_source(code: ErrorCode, message: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            source: Some(source.into()),
            context: HashMap::new(),
            retryable: matches!(code, ErrorCode::ConnectionTimeout | ErrorCode::PoolExhausted),
        }
    }

    pub fn retryable(&self) -> bool {
        self.retryable
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, Error>;

impl From<mongodb::error::Error> for Error {
    fn from(err: mongodb::error::Error) -> Self {
        let code = if err.is_timeout() {
            ErrorCode::ConnectionTimeout
        } else if err.is_authentication() {
            ErrorCode::AuthenticationFailed
        } else {
            ErrorCode::ConnectionFailed
        };
        Self::with_source(code, err.to_string(), "mongodb driver")
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        let code = match err.kind() {
            std::io::ErrorKind::NotFound => ErrorCode::ConfigNotFound,
            std::io::ErrorKind::PermissionDenied => ErrorCode::ConfigPermissionDenied,
            _ => ErrorCode::ConfigParseError,
        };
        Self::new(code, err.to_string())
    }
}

impl From<toml::de::Error> for Error {
    fn from(err: toml::de::Error) -> Self {
        Self::new(ErrorCode::ConfigParseError, err.to_string())
    }
}

impl From<toml::ser::Error> for Error {
    fn from(err: toml::ser::Error) -> Self {
        Self::new(ErrorCode::ConfigParseError, err.to_string())
    }
}