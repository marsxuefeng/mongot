//! 连接配置

use crate::error::{Error, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::PathBuf;
use uuid::Uuid;

/// MongoDB 连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// 连接唯一 ID (UUID)
    pub id: ConnectionId,

    /// 连接显示名称
    pub name: String,

    /// 连接类型
    #[serde(rename = "type")]
    pub conn_type: ConnectionType,

    /// 主机地址 (IP 或域名)
    pub host: String,

    /// 端口号 (默认 27017)
    pub port: u16,

    /// 数据库名称 (用于认证)
    pub auth_database: Option<String>,

    /// 连接选项
    pub options: ConnectionOptions,

    /// 创建时间
    pub created_at: DateTime<Utc>,

    /// 最后使用时间
    pub last_used_at: Option<DateTime<Utc>>,
}

impl ConnectionConfig {
    pub fn new(name: String, host: String, port: u16) -> Self {
        Self {
            id: ConnectionId::new(),
            name,
            conn_type: ConnectionType::Standard,
            host,
            port,
            auth_database: None,
            options: ConnectionOptions::default(),
            created_at: Utc::now(),
            last_used_at: None,
        }
    }

    /// 从 MongoDB URI 解析
    pub fn from_uri(uri: &str) -> Result<Self> {
        // 简单的 URI 解析
        // 格式: mongodb://[username:password@]host[:port][/database][?options]
        if !uri.starts_with("mongodb://") {
            return Err(Error::new(
                crate::error::ErrorCode::ConfigParseError,
                "Invalid MongoDB URI: must start with mongodb://",
            ));
        }

        let uri = uri.strip_prefix("mongodb://").unwrap();

        // 解析认证信息
        let (auth_part, rest) = match uri.find('@') {
            Some(idx) => uri.split_at(idx),
            None => ("", uri),
        };

        let (username, password) = if !auth_part.is_empty() {
            match auth_part.find(':') {
                Some(idx) => (Some(auth_part[..idx].to_string()), Some(auth_part[idx + 1..].to_string())),
                None => (Some(auth_part.to_string()), None),
            }
        } else {
            (None, None)
        };

        // 解析主机和端口
        let rest = if auth_part.is_empty() { uri } else { &rest[1..] };
        let (host_port, database) = match rest.find('/') {
            Some(idx) => (rest[..idx].to_string(), Some(rest[idx + 1..].to_string())),
            None => (rest.to_string(), None),
        };

        let (host, port) = match host_port.find(':') {
            Some(idx) => (host_port[..idx].to_string(), host_port[idx + 1..].parse().unwrap_or(27017)),
            None => (host_port, 27017),
        };

        let mut config = Self::new("Unnamed".to_string(), host, port);
        config.auth_database = database;

        Ok(config)
    }

    /// 转换为 MongoDB URI
    pub fn to_uri(&self, password: &str) -> String {
        let mut uri = format!("mongodb://");
        // TODO: 添加用户名和密码
        uri.push_str(&self.host);
        uri.push(':');
        uri.push_str(&self.port.to_string());
        if let Some(ref db) = self.auth_database {
            uri.push('/');
            uri.push_str(db);
        }
        uri
    }

    /// 验证配置
    pub fn validate(&self) -> Result<()> {
        // 主机验证
        if self.host.is_empty() {
            return Err(Error::new(
                crate::error::ErrorCode::ConfigParseError,
                "Host cannot be empty",
            ));
        }

        // 端口验证
        if self.port == 0 || self.port > 65535 {
            return Err(Error::new(
                crate::error::ErrorCode::ConfigParseError,
                "Invalid port number",
            ));
        }

        Ok(())
    }
}

/// 连接类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    /// 标准连接
    Standard,
    /// Replica 集
    ReplicaSet,
    /// MongoDB Atlas
    Atlas,
}

/// 连接选项
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConnectionOptions {
    /// 是否使用 TLS/SSL
    pub tls: Option<bool>,
    /// TLS 证书文件路径
    pub tls_ca_file: Option<PathBuf>,
    ///Replica 集名称
    pub replica_set: Option<String>,
    /// 读优先级
    pub read_preference: Option<ReadPreference>,
    /// 连接超时 (毫秒)
    pub connect_timeout_ms: Option<u64>,
    /// socket 超时 (毫秒)
    pub socket_timeout_ms: Option<u64>,
    /// 最大连接池大小
    pub max_pool_size: Option<u32>,
    /// 最小连接池大小
    pub min_pool_size: Option<u32>,
}

/// 读优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadPreference {
    Primary,
    PrimaryPreferred,
    Secondary,
    SecondaryPreferred,
    Nearest,
}

/// 连接元数据 (存储在配置文件中，不含密码)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionMeta {
    pub id: ConnectionId,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub auth_database: Option<String>,
    pub conn_type: ConnectionType,
    pub default_database: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub color: Option<String>,
}

/// 凭据 (存储在 Keychain 中)
#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

/// 连接 ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionId(pub Uuid);

impl ConnectionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ConnectionId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ConnectionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}