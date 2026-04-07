//! 连接池实现

use super::{config::ConnectionConfig, ConnectionId, ConnectionManager};
use crate::client::MongoConnection;
use crate::error::{Error, Result};
use std::sync::Arc;
use tokio::sync::RwLock;

/// 连接池
pub struct ConnectionPool {
    /// 连接管理器
    manager: Arc<ConnectionManager>,

    /// 最大连接数
    max_size: usize,

    /// 最小空闲连接数
    min_idle: usize,

    /// 空闲连接 ID 列表
    idle: RwLock<Vec<ConnectionId>>,

    /// 连接等待队列容量
    wait_capacity: usize,
}

impl ConnectionPool {
    /// 创建新的连接池
    pub fn new(manager: Arc<ConnectionManager>, max_size: usize, min_idle: usize) -> Self {
        Self {
            manager,
            max_size: max_size.max(1),
            min_idle: min_idle.min(max_size),
            idle: RwLock::new(Vec::new()),
            wait_capacity: 100,
        }
    }

    /// 从池中获取连接
    pub async fn acquire(&self, config: &ConnectionConfig, password: &str) -> Result<PooledConnection> {
        // 尝试从空闲队列获取
        let idle = self.idle.read().await;
        if let Some(id) = idle.first() {
            if self.manager.is_connected(id) {
                return Ok(PooledConnection {
                    id: id.clone(),
                    pool: Arc::new(self.clone_inner()),
                });
            }
        }
        drop(idle);

        // 需要创建新连接
        let id = self.manager.connect(config, password).await?;

        Ok(PooledConnection {
            id,
            pool: Arc::new(self.clone_inner()),
        })
    }

    /// 将连接归还到池中
    pub async fn release(&self, id: ConnectionId) {
        if self.manager.is_connected(&id) {
            let mut idle = self.idle.write().await;
            if idle.len() < self.max_size {
                idle.push(id);
            }
        }
    }

    /// 关闭空闲连接
    pub async fn prune_idle(&self) -> Result<usize> {
        let mut idle = self.idle.write().await;
        let mut closed = 0;

        // 关闭超过最小空闲数的连接
        while idle.len() > self.min_idle {
            if let Some(id) = idle.pop() {
                self.manager.disconnect(&id).await.ok();
                closed += 1;
            }
        }

        Ok(closed)
    }

    fn clone_inner(&self) -> ConnectionPool {
        Self {
            manager: self.manager.clone(),
            max_size: self.max_size,
            min_idle: self.min_idle,
            idle: RwLock::new(Vec::new()),
            wait_capacity: self.wait_capacity,
        }
    }
}

/// 从连接池获取的连接
pub struct PooledConnection {
    id: ConnectionId,
    pool: Arc<ConnectionPool>,
}

impl PooledConnection {
    /// 获取内部连接
    pub fn get(&self) -> Result<Arc<MongoConnection>> {
        self.pool.manager.get_connection(&self.id)
    }

    /// 归还连接到池
    pub async fn release(self) {
        self.pool.release(self.id.clone()).await;
    }
}

impl Drop for PooledConnection {
    fn drop(&mut self) {
        // 异步归还连接
        let id = self.id.clone();
        let pool = self.pool.clone();
        let _ = tokio::spawn(async move {
            pool.release(id).await;
        });
    }
}