//! 配置存储

use crate::connection::{ConnectionMeta, ConnectionConfig, ConnectionId};
use crate::error::{Error, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: String,
    pub user: UserConfig,
    pub settings: GlobalSettings,
    pub templates: Vec<QueryTemplate>,
    pub history_config: HistoryConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            user: UserConfig::default(),
            settings: GlobalSettings::default(),
            templates: Vec::new(),
            history_config: HistoryConfig::default(),
        }
    }
}

/// 用户配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub username: Option<String>,
    pub theme: String,
    pub language: String,
    pub colors: UserColors,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            username: None,
            theme: "dark".to_string(),
            language: "en".to_string(),
            colors: UserColors::default(),
        }
    }
}

/// 用户颜色配置
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserColors {
    pub connections: HashMap<String, String>,
}

/// 全局设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    pub default_page_size: u32,
    pub max_page_size: u32,
    pub query_timeout: u64,
    pub default_batch_size: u32,
    pub auto_save: bool,
    pub auto_save_interval: u64,
    pub max_history_entries: usize,
    pub max_templates: usize,
    pub log_level: String,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            default_page_size: 20,
            max_page_size: 1000,
            query_timeout: 30,
            default_batch_size: 20,
            auto_save: true,
            auto_save_interval: 60,
            max_history_entries: 100,
            max_templates: 50,
            log_level: "info".to_string(),
        }
    }
}

/// 配置存储 trait
pub trait ConfigStorage: Send + Sync {
    fn load(&self) -> Result<AppConfig>;
    fn save(&self, config: &AppConfig) -> Result<()>;
    fn list_connections(&self) -> Result<Vec<ConnectionMeta>>;
    fn save_connection(&self, meta: &ConnectionMeta) -> Result<()>;
    fn delete_connection(&self, id: &ConnectionId) -> Result<()>;
}

/// TOML 文件存储实现
pub struct TomlConfigStore {
    path: PathBuf,
}

impl TomlConfigStore {
    pub fn new(config_dir: PathBuf) -> Self {
        Self {
            path: config_dir.join("config.toml"),
        }
    }

    pub fn backup(&self) -> Result<PathBuf> {
        let backup_path = self.path.with_extension("toml.bak");
        if self.path.exists() {
            std::fs::copy(&self.path, &backup_path)?;
        }
        Ok(backup_path)
    }
}

impl ConfigStorage for TomlConfigStore {
    fn load(&self) -> Result<AppConfig> {
        if !self.path.exists() {
            return Ok(AppConfig::default());
        }
        let content = std::fs::read_to_string(&self.path)?;
        toml::from_str(&content).map_err(Error::from)
    }

    fn save(&self, config: &AppConfig) -> Result<()> {
        let content = toml::to_string_pretty(config)?;
        // 确保目录存在
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&self.path, content)?;
        Ok(())
    }

    fn list_connections(&self) -> Result<Vec<ConnectionMeta>> {
        let config = self.load()?;
        Ok(config.connections.unwrap_or_default())
    }

    fn save_connection(&self, meta: &ConnectionMeta) -> Result<()> {
        // 实现保存连接
        Ok(())
    }

    fn delete_connection(&self, id: &ConnectionId) -> Result<()> {
        // 实现删除连接
        Ok(())
    }
}

// 在 AppConfig 中添加 connections 字段的扩展
impl AppConfig {
    #[serde(default)]
    pub connections: Option<Vec<ConnectionMeta>>,
}