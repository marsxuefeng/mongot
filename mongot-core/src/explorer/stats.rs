//! 统计信息

use chrono::{DateTime, Utc};

/// 集合统计
#[derive(Debug, Clone)]
pub struct CollectionStats {
    pub name: String,
    pub database: String,
    pub collection_type: super::CollectionType,
    pub document_count: i64,
    pub size: i64,
    pub storage_size: i64,
    pub index_size: i64,
    pub free_storage_size: i64,
    pub index_count: i32,
    pub avg_doc_size: i64,
    pub compression_ratio: f64,
    pub fragmentation_size: i64,
    pub modified: Option<DateTime<Utc>>,
}