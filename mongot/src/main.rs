//! mongot - MongoDB TUI 客户端入口

use mongot_core::{
    config::{GlobalSettings, TomlConfigStore},
    connection::{ConnectionConfig, ConnectionType},
    error,
};
use std::path::PathBuf;
use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    tracing::info!("Starting mongot {}", env!("CARGO_PKG_VERSION"));

    // 初始化配置目录
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mongot");

    if let Err(e) = std::fs::create_dir_all(&config_dir) {
        tracing::error!("Failed to create config directory: {}", e);
    }

    // 加载配置
    let store = TomlConfigStore::new(config_dir.clone());
    let config = store.load().unwrap_or_default();
    tracing::info!("Loaded config with {} templates", config.templates.len());

    // 测试连接配置解析
    let test_config = ConnectionConfig {
        id: mongot_core::connection::ConnectionId::new(),
        name: "test".to_string(),
        conn_type: ConnectionType::Standard,
        host: "localhost".to_string(),
        port: 27017,
        auth_database: Some("admin".to_string()),
        options: Default::default(),
        created_at: chrono::Utc::now(),
        last_used_at: None,
    };

    tracing::info!("Test connection URI: {}", test_config.to_uri("password"));

    // TODO: 启动 TUI
    println!("mongot v{} - MongoDB TUI Client", env!("CARGO_PKG_VERSION"));
    println!("Config directory: {:?}", config_dir);
    println!("Press Ctrl+C to exit");

    // 简单的事件循环
    std::panic::set_hook(Box::new(|info| {
        tracing::error!("Panic: {}", info);
    }));

    // 等待 Ctrl+C
    std::thread::park();
}