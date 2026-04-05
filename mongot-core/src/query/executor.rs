//! 查询执行器

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// 查询选项
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryOptions {
    /// 批次大小
    pub batch_size: Option<i32>,
    /// 跳过数量
    pub skip: Option<i64>,
    /// 限制数量
    pub limit: Option<i64>,
    /// 排序
    pub sort: Option<String>,
    /// 投影
    pub projection: Option<String>,
    /// 游标类型
    pub cursor_type: CursorType,
    /// 最大执行时间 (毫秒)
    pub max_time_ms: Option<i64>,
    /// 允许磁盘使用
    pub allow_disk_use: bool,
    /// 注释
    pub comment: Option<String>,
}

/// 游标类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CursorType {
    #[default]
    NonTailable,
    Tailable,
    TailableAwait,
}

/// 聚合选项
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AggregateOptions {
    pub batch_size: Option<i32>,
    pub max_time_ms: Option<i64>,
    pub allow_disk_use: bool,
    pub comment: Option<String>,
    pub cursor_type: CursorType,
}

/// 查询结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub documents: Vec<String>,  // JSON 字符串
    pub total_count: Option<i64>,
    pub execution_time_ms: u64,
    pub cursor_id: Option<i64>,
    pub has_more: bool,
    pub warnings: Vec<String>,
    pub stats: QueryStats,
}

impl Default for QueryResult {
    fn default() -> Self {
        Self {
            documents: Vec::new(),
            total_count: None,
            execution_time_ms: 0,
            cursor_id: None,
            has_more: false,
            warnings: Vec::new(),
            stats: QueryStats::default(),
        }
    }
}

/// 查询统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryStats {
    pub documents_scanned: i64,
    pub documents_returned: i64,
    pub index_used: Option<String>,
    pub stage: Option<String>,
    pub memory_used: Option<i64>,
    pub used_disk: bool,
}

/// 查询类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    Find,
    FindOne,
    InsertOne,
    InsertMany,
    UpdateOne,
    UpdateMany,
    ReplaceOne,
    DeleteOne,
    DeleteMany,
    Count,
    Distinct,
    Aggregate,
    Explain,
    Unknown,
}