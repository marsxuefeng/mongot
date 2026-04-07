//! 查询历史

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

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

impl HistoryEntry {
    pub fn new(query: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            query: query.to_string(),
            database: None,
            collection: None,
            executed_at: Utc::now(),
            duration_ms: 0,
            success: true,
            error: None,
            document_count: None,
        }
    }

    pub fn with_result(mut self, success: bool, duration_ms: u64, document_count: Option<i64>) -> Self {
        self.success = success;
        self.duration_ms = duration_ms;
        self.document_count = document_count;
        self
    }

    pub fn with_error(mut self, error: String) -> Self {
        self.success = false;
        self.error = Some(error);
        self
    }

    pub fn with_context(mut self, database: &str, collection: &str) -> Self {
        self.database = Some(database.to_string());
        self.collection = Some(collection.to_string());
        self
    }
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

/// 查询历史管理器
#[derive(Debug, Clone)]
pub struct HistoryManager {
    entries: VecDeque<HistoryEntry>,
    config: HistoryConfig,
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}

impl HistoryManager {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            config: HistoryConfig::default(),
        }
    }

    pub fn with_config(config: HistoryConfig) -> Self {
        Self {
            entries: VecDeque::new(),
            config,
        }
    }

    /// 添加历史记录
    pub fn add(&mut self, entry: HistoryEntry) {
        // 如果记录失败且配置不记录失败，则跳过
        if !entry.success && !self.config.record_failures {
            return;
        }

        // 超过最大条目数时移除最旧的记录
        while self.entries.len() >= self.config.max_entries {
            self.entries.pop_front();
        }

        self.entries.push_back(entry);
    }

    /// 获取历史记录列表
    pub fn list(&self, limit: usize) -> Vec<&HistoryEntry> {
        self.entries.iter().rev().take(limit).collect()
    }

    /// 搜索历史记录
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry> {
        let query_lower = query.to_lowercase();
        self.entries
            .iter()
            .filter(|e| e.query.to_lowercase().contains(&query_lower))
            .collect()
    }

    /// 获取最近的成功查询
    pub fn recent_successful(&self, limit: usize) -> Vec<&HistoryEntry> {
        self.entries
            .iter()
            .rev()
            .filter(|e| e.success)
            .take(limit)
            .collect()
    }

    /// 清空历史记录
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// 加载历史记录
    pub fn load(&mut self, entries: Vec<HistoryEntry>) {
        self.entries = entries.into();
        // 确保不超过最大条目数
        while self.entries.len() > self.config.max_entries {
            self.entries.pop_front();
        }
    }

    /// 导出历史记录
    pub fn export(&self) -> Vec<HistoryEntry> {
        self.entries.iter().cloned().collect()
    }

    /// 获取条目数量
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 检查是否为空
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_manager() {
        let mut manager = HistoryManager::new();

        // 添加记录
        let entry = HistoryEntry::new("db.users.find({})");
        manager.add(entry);

        assert_eq!(manager.len(), 1);

        // 列出记录
        let list = manager.list(10);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].query, "db.users.find({})");
    }

    #[test]
    fn test_history_limit() {
        let config = HistoryConfig {
            max_entries: 3,
            retention_days: 30,
            record_failures: true,
        };
        let mut manager = HistoryManager::with_config(config);

        manager.add(HistoryEntry::new("query1"));
        manager.add(HistoryEntry::new("query2"));
        manager.add(HistoryEntry::new("query3"));
        manager.add(HistoryEntry::new("query4"));

        assert_eq!(manager.len(), 3);
        assert_eq!(manager.list(10)[0].query, "query4");
    }
}