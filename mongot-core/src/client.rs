//! MongoDB 客户端 trait 和实现

use crate::connection::{ConnectionConfig, ConnectionId};
use crate::error::{Error, Result};
use crate::explorer::{CollectionInfo, DatabaseInfo, IndexInfo};
use crate::query::{AggregateOptions, QueryOptions, QueryResult};
use crate::result::{DeleteResult, InsertResult, UpdateResult};
use mongodb::bson::Document;
use std::sync::Arc;

/// MongoDB 客户端 trait - 抽象数据库操作
pub trait MongoClient: Send + Sync {
    /// 获取连接 ID
    fn id(&self) -> &ConnectionId;

    /// 测试连接是否有效
    fn ping(&self) -> Result<()>;

    /// 列出所有数据库
    fn list_databases(&self) -> Result<Vec<DatabaseInfo>>;

    /// 获取数据库中的集合列表
    fn list_collections(&self, db: &str) -> Result<Vec<CollectionInfo>>;

    /// 执行查询
    fn execute(&self, query: &str, options: QueryOptions) -> Result<QueryResult>;

    /// 执行聚合管道
    fn aggregate(&self, db: &str, collection: &str, pipeline: Vec<Document>, options: AggregateOptions) -> Result<QueryResult>;

    /// 插入文档
    fn insert(&self, database: &str, collection: &str, documents: Vec<Document>) -> Result<InsertResult>;

    /// 更新文档
    fn update(&self, database: &str, collection: &str, filter: Document, update: Document, many: bool) -> Result<UpdateResult>;

    /// 删除文档
    fn delete(&self, database: &str, collection: &str, filter: Document, many: bool) -> Result<DeleteResult>;

    /// 获取集合统计信息
    fn get_stats(&self, database: &str, collection: &str) -> Result<crate::explorer::CollectionStats>;

    /// 获取索引信息
    fn list_indexes(&self, database: &str, collection: &str) -> Result<Vec<IndexInfo>>;
}

/// MongoDB 连接实现
pub struct MongoConnection {
    client: mongodb::Client,
    config: ConnectionConfig,
    id: ConnectionId,
}

impl MongoConnection {
    /// 创建新连接
    pub async fn connect(config: &ConnectionConfig, password: &str) -> Result<Self> {
        let uri = config.to_uri(password);
        let client = mongodb::Client::(uri.as_str())
            .await
            .map_err(|e| Error::from(e))?;

        Ok(Self {
            client,
            config: config.clone(),
            id: config.id.clone(),
        })
    }

    /// 获取内部 client 引用
    pub fn client(&self) -> &mongodb::Client {
        &self.client
    }

    /// 获取数据库
    pub fn database(&self, name: &str) -> mongodb::Database {
        self.client.database(name)
    }
}

impl MongoClient for MongoConnection {
    fn id(&self) -> &ConnectionId {
        &self.id
    }

    fn ping(&self) -> Result<()> {
        // 同步 ping
        let runtime = tokio::runtime::Handle::current();
        runtime.block_on(async {
            self.client
                .default_database()
                .ok_or_else(|| Error::new(crate::error::ErrorCode::ConnectionFailed, "No default database"))?;
            Ok(())
        })
    }

    fn list_databases(&self) -> Result<Vec<DatabaseInfo>> {
        let runtime = tokio::runtime::Handle::current();
        runtime.block_on(async {
            let mut cursor = self.client.list_databases(None, None).await.map_err(Error::from)?;
            let mut databases = Vec::new();
            while cursor.advance().await.map_err(Error::from)? {
                let db = cursor.current();
                databases.push(DatabaseInfo {
                    name: db.get_str("name").unwrap_or("").to_string(),
                    size_bytes: db.get_i64("sizeOnDisk").unwrap_or(0),
                    collection_count: 0, // 需要单独查询
                    avg_collection_size: 0,
                    storage_size: 0,
                    free_storage_size: 0,
                    index_size: 0,
                    data_size: 0,
                });
            }
            Ok(databases)
        })
    }

    fn list_collections(&self, db: &str) -> Result<Vec<CollectionInfo>> {
        let runtime = tokio::runtime::Handle::current();
        runtime.block_on(async {
            let database = self.client.database(db);
            let mut cursor = database.list_collections(None, None).await.map_err(Error::from)?;
            let mut collections = Vec::new();
            while cursor.advance().await.map_err(Error::from)? {
                let col = cursor.current();
                collections.push(CollectionInfo {
                    database: db.to_string(),
                    name: col.get_str("name").unwrap_or("").to_string(),
                    collection_type: crate::explorer::CollectionType::Collection,
                    document_count: 0,
                    avg_doc_size: 0,
                    index_count: 0,
                    storage_size: 0,
                    size: 0,
                    modified: None,
                    created: None,
                });
            }
            Ok(collections)
        })
    }

    fn execute(&self, _query: &str, _options: QueryOptions) -> Result<QueryResult> {
        // TODO: 实现 MQL 解析和执行
        Err(Error::new(
            crate::error::ErrorCode::QueryParseError,
            "Query execution not yet implemented",
        ))
    }

    fn aggregate(&self, _db: &str, _collection: &str, _pipeline: Vec<Document>, _options: AggregateOptions) -> Result<QueryResult> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Aggregation not yet implemented",
        ))
    }

    fn insert(&self, _database: &str, _collection: &str, _documents: Vec<Document>) -> Result<InsertResult> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Insert not yet implemented",
        ))
    }

    fn update(&self, _database: &str, _collection: &str, _filter: Document, _update: Document, _many: bool) -> Result<UpdateResult> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Update not yet implemented",
        ))
    }

    fn delete(&self, _database: &str, _collection: &str, _filter: Document, _many: bool) -> Result<DeleteResult> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Delete not yet implemented",
        ))
    }

    fn get_stats(&self, _database: &str, _collection: &str) -> Result<crate::explorer::CollectionStats> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Stats not yet implemented",
        ))
    }

    fn list_indexes(&self, _database: &str, _collection: &str) -> Result<Vec<IndexInfo>> {
        Err(Error::new(
            crate::error::ErrorCode::QueryExecutionError,
            "Indexes not yet implemented",
        ))
    }
}