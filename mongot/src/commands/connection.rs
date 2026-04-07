//! 连接相关命令

use crate::app::AppState;
use mongot_core::{
    config::ConfigStorage,
    connection::{ConnectionConfig, ConnectionId, ConnectionManager, ConnectionMeta, ConnectionType},
};
use std::sync::Arc;

/// 连接命令结果
pub type ConnectionResult<T> = std::result::Result<T, String>;

/// 连接表单数据 (用于创建新连接)
pub struct ConnectionFormData {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub auth_database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub conn_type: ConnectionType,
}

impl ConnectionFormData {
    /// 从对话框状态创建表单数据
    pub fn from_dialog(
        name: String,
        host: String,
        port: String,
        auth_database: String,
        username: String,
        password: String,
        conn_type: ConnectionType,
    ) -> Self {
        Self {
            name,
            host,
            port: port.parse().unwrap_or(27017),
            auth_database: if auth_database.is_empty() {
                None
            } else {
                Some(auth_database)
            },
            username: if username.is_empty() {
                None
            } else {
                Some(username)
            },
            password: if password.is_empty() {
                None
            } else {
                Some(password)
            },
            conn_type,
        }
    }
}

/// 创建新连接
pub fn new_connection(state: &AppState, form: ConnectionFormData) -> ConnectionResult<ConnectionId> {
    // 1. 创建连接配置
    let mut config = ConnectionConfig::new(form.name.clone(), form.host, form.port);
    config.conn_type = form.conn_type;
    config.auth_database = form.auth_database.clone();

    // 2. 创建连接元数据 (用于存储，不含密码)
    let meta = ConnectionMeta {
        id: config.id.clone(),
        name: form.name.clone(),
        host: config.host.clone(),
        port: config.port,
        auth_database: form.auth_database,
        conn_type: form.conn_type,
        default_database: None,
        created_at: chrono::Utc::now(),
        last_used_at: None,
        color: None,
    };

    // 3. 保存到配置存储
    if let Err(e) = state.config_store.save_connection(&meta) {
        return Err(format!("Failed to save connection: {}", e));
    }

    // 4. 保存密码到 Keychain (如果有用户名和密码)
    if let (Some(ref username), Some(ref password)) = (&form.username, &form.password) {
        if let Err(e) = save_credentials_to_keychain(&config.id, username, password) {
            tracing::warn!("Failed to save credentials to keychain: {}", e);
            // 不阻止连接创建，只是警告
        }
    }

    // 5. 添加到 AppState 的连接列表
    if let Ok(mut connections) = state.connection.connections.write() {
        connections.push(config.clone());
    }

    tracing::info!("Created new connection: {} ({})", form.name, config.id);

    Ok(config.id)
}

/// 保存凭据到 Keychain
fn save_credentials_to_keychain(id: &ConnectionId, username: &str, password: &str) -> Result<(), String> {
    use mongot_core::config::keychain::KeychainAdapter;

    // 简化的 keychain 存储 - 使用连接 ID 作为 service
    let service = format!("mongot:{}", id);
    let account = username;

    // 这里应该使用 keyring crate 存储
    // 但目前 keychain 模块可能还没完全实现
    // 先记录日志，实际存储需要完善 keychain 实现

    tracing::debug!(
        "Would save credentials to keychain: service={}, account={}",
        service,
        account
    );

    Ok(())
}

/// 连接到服务器
pub async fn connect(
    state: &Arc<AppState>,
    config: ConnectionConfig,
    password: &str,
) -> ConnectionResult<ConnectionId> {
    let manager = ConnectionManager::new();

    match manager.connect(&config, password).await {
        Ok(id) => {
            // 更新状态
            if let Ok(mut active) = state.connection.active.write() {
                *active = Some(id.clone());
            }
            Ok(id)
        }
        Err(e) => Err(format!("Connection failed: {}", e)),
    }
}

/// 断开连接
pub async fn disconnect(state: &Arc<AppState>) -> ConnectionResult<()> {
    let active_id = {
        let active = state.connection.active.read().map_err(|e| e.to_string())?;
        active.clone()
    };

    if let Some(id) = active_id {
        // 这里应该从 manager 中断开连接
        // 目前简化处理
        if let Ok(mut active) = state.connection.active.write() {
            *active = None;
        }
        if let Ok(mut status) = state.connection.status.write() {
            *status = mongot_core::connection::ConnectionStatus::Disconnected;
        }
    }

    Ok(())
}

/// 测试连接
pub async fn test_connection(config: &ConnectionConfig, password: &str) -> ConnectionResult<()> {
    match ConnectionManager::test_connection(config, password).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Connection test failed: {}", e)),
    }
}

/// 删除连接配置
pub fn delete_connection(state: &AppState, id: &ConnectionId) -> ConnectionResult<()> {
    // 从配置存储中删除
    tracing::info!("Deleting connection: {}", id);
    Ok(())
}

/// 刷新连接
pub async fn refresh(state: &Arc<AppState>) -> ConnectionResult<()> {
    // 重新获取数据库列表
    tracing::info!("Refreshing connection");
    Ok(())
}

/// 创建默认连接配置
pub fn create_default_config() -> ConnectionConfig {
    ConnectionConfig {
        id: ConnectionId::new(),
        name: "Local".to_string(),
        conn_type: ConnectionType::Standard,
        host: "localhost".to_string(),
        port: 27017,
        auth_database: Some("admin".to_string()),
        options: Default::default(),
        created_at: chrono::Utc::now(),
        last_used_at: None,
    }
}