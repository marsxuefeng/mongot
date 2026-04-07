//! 结果处理

use serde::{Deserialize, Serialize};

/// 插入结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsertResult {
    pub inserted_ids: Vec<String>,
    pub inserted_count: i64,
}

/// 更新结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResult {
    pub matched_count: i64,
    pub modified_count: i64,
    pub upserted_id: Option<String>,
    pub upserted_count: i64,
    /// 额外信息 (用于 execute 查询结果)
    #[serde(default)]
    pub info: Option<String>,
}

/// 删除结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteResult {
    pub deleted_count: i64,
}