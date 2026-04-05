//! 查询历史

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 历史记录条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub query: String,
    pub database: Option<String>,
    pub collection: Option<String>,
    pub executed_at: DateTime<Utc>,
    pub duration_ms: u64,
    pub success: bool,
    pub error: Option<String>,
    pub document_count: Option<i64>,
}

/// 历史配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryConfig {
    pub max_entries: usize,
    pub retention_days: u32,
    pub record_failures: bool,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            max_entries: 100,
            retention_days: 30,
            record_failures: true,
        }
    }
}