//! 元数据定义

use chrono::{DateTime, Utc};

/// 数据库信息
#[derive(Debug, Clone)]
pub struct DatabaseInfo {
    pub name: String,
    pub size_bytes: i64,
    pub collection_count: i64,
    pub avg_collection_size: i64,
    pub storage_size: i64,
    pub free_storage_size: i64,
    pub index_size: i64,
    pub data_size: i64,
}

/// 集合信息
#[derive(Debug, Clone)]
pub struct CollectionInfo {
    pub database: String,
    pub name: String,
    pub collection_type: CollectionType,
    pub document_count: i64,
    pub avg_doc_size: i64,
    pub index_count: i32,
    pub storage_size: i64,
    pub size: i64,
    pub modified: Option<DateTime<Utc>>,
    pub created: Option<DateTime<Utc>>,
}

/// 集合类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionType {
    Collection,
    View,
    TimeSeries,
    System,
}

/// 索引信息
#[derive(Debug, Clone)]
pub struct IndexInfo {
    pub name: String,
    pub keys: Vec<IndexKey>,
    pub unique: bool,
    pub sparse: bool,
    pub ttl: Option<i64>,
    pub version: i32,
    pub index_type: IndexType,
    pub created: Option<DateTime<Utc>>,
    pub partial_filter_expression: Option<String>,
}

/// 索引键
#[derive(Debug, Clone)]
pub struct IndexKey {
    pub field: String,
    pub order: SortOrder,
}

/// 排序方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// 索引类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    Normal,
    Unique,
    Text,
    Geospatial,
    Hash,
    Ttl,
    Compound,
}