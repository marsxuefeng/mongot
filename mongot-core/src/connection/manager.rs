//! 连接管理器

use super::{config::*, ConnectionId, Credentials};
use crate::client::{MongoClient, MongoConnection};
use crate::error::{Error, Result};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc;

/// 连接管理器 - 管理多个 MongoDB 连接
pub struct ConnectionManager {
    /// 活跃连接
    connections: RwLock<HashMap<ConnectionId, Arc<MongoConnection>>>,

    /// 连接配置缓存
    configs: RwLock<HashMap<ConnectionId, ConnectionConfig>>,
}

impl ConnectionManager {
    /// 创建新的连接管理器
    pub fn new() -> Self {
        Self {
            connections: RwLock::new(HashMap::new()),
            configs: RwLock::new(HashMap::new()),
        }
    }

    /// 创建新连接
    pub async fn connect(&self, config: &ConnectionConfig, password: &str) -> Result<ConnectionId> {
        let connection = MongoConnection::connect(config, password).await?;

        let id = config.id.clone();
        self.connections
            .write()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?
            .insert(id.clone(), Arc::new(connection));

        self.configs
            .write()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?
            .insert(id.clone(), config.clone());

        Ok(id)
    }

    /// 断开连接
    pub async fn disconnect(&self, id: &ConnectionId) -> Result<()> {
        let mut connections = self
            .connections
            .write()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?;

        connections.remove(id);

        let mut configs = self
            .configs
            .write()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?;

        configs.remove(id);

        Ok(())
    }

    /// 获取连接
    pub fn get_connection(&self, id: &ConnectionId) -> Result<Arc<MongoConnection>> {
        let connections = self
            .connections
            .read()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?;

        connections
            .get(id)
            .cloned()
            .ok_or_else(|| Error::new(crate::error::ErrorCode::ConnectionFailed, "Connection not found"))
    }

    /// 获取所有连接配置
    pub fn list_configs(&self) -> Result<Vec<ConnectionConfig>> {
        let configs = self
            .configs
            .read()
            .map_err(|_| Error::new(crate::error::ErrorCode::ConnectionFailed, "Lock poisoned"))?;

        Ok(configs.values().cloned().collect())
    }

    /// 测试连接
    pub async fn test_connection(config: &ConnectionConfig, password: &str) -> Result<()> {
        let connection = MongoConnection::connect(config, password).await?;
        connection.ping()?;
        Ok(())
    }

    /// 检查连接是否活跃
    pub fn is_connected(&self, id: &ConnectionId) -> bool {
        if let Ok(connections) = self.connections.read() {
            connections.contains_key(id)
        } else {
            false
        }
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 连接状态
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionStatus {
    /// 未连接
    Disconnected,
    /// 连接中
    Connecting,
    /// 已连接
    Connected,
    /// 连接失败
    Failed(String),
}

impl Default for ConnectionStatus {
    fn default() -> Self {
        Self::Disconnected
    }
}