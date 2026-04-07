//! MongoDB 客户端 trait 和实现

use crate::connection::{ConnectionConfig, ConnectionId};
use crate::error::{Error, Result};
use crate::explorer::{CollectionInfo, DatabaseInfo, IndexInfo};
use crate::query::{AggregateOptions, QueryOptions, QueryResult, QueryStats, QueryType};
use crate::result::{DeleteResult, InsertResult, UpdateResult};
use futures::stream::StreamExt;
use mongodb::bson::Document;

/// MongoDB 客户端 trait - 抽象数据库操作
pub trait MongoClient: Send + Sync {
    fn id(&self) -> &ConnectionId;
    fn ping(&self) -> Result<()>;
    fn list_databases(&self) -> Result<Vec<DatabaseInfo>>;
    fn list_collections(&self, db: &str) -> Result<Vec<CollectionInfo>>;
    fn execute(&self, query: &str, options: QueryOptions) -> Result<QueryResult>;
    fn aggregate(&self, db: &str, collection: &str, pipeline: Vec<Document>, options: AggregateOptions) -> Result<QueryResult>;
    fn insert(&self, database: &str, collection: &str, documents: Vec<Document>) -> Result<InsertResult>;
    fn update(&self, database: &str, collection: &str, filter: Document, update: Document, many: bool) -> Result<UpdateResult>;
    fn delete(&self, database: &str, collection: &str, filter: Document, many: bool) -> Result<DeleteResult>;
    fn get_stats(&self, database: &str, collection: &str) -> Result<crate::explorer::CollectionStats>;
    fn list_indexes(&self, database: &str, collection: &str) -> Result<Vec<IndexInfo>>;
}

/// MongoDB 连接实现
pub struct MongoConnection {
    client: mongodb::Client,
    config: ConnectionConfig,
    id: ConnectionId,
}

impl MongoConnection {
    pub async fn connect(config: &ConnectionConfig, password: &str) -> Result<Self> {
        let uri = config.to_uri(password);
        let client = mongodb::Client::with_uri_str(uri.as_str())
            .await
            .map_err(|e| Error::from(e))?;
        Ok(Self { client, config: config.clone(), id: config.id.clone() })
    }
    pub fn client(&self) -> &mongodb::Client { &self.client }
    pub fn database(&self, name: &str) -> mongodb::Database { self.client.database(name) }

    /// 解析 JSON 字符串为 Document
    fn parse_json(json_str: &str) -> Result<Document> {
        use crate::error::ErrorCode;
        if json_str.trim().is_empty() || json_str.trim() == "{}" {
            return Ok(Document::new());
        }
        let parsed: mongodb::bson::Bson = serde_json::from_str(json_str)
            .map_err(|e| Error::new(ErrorCode::QueryParseError, format!("JSON parse error: {}", e)))?;
        match parsed {
            mongodb::bson::Bson::Document(doc) => Ok(doc),
            _ => Err(Error::new(ErrorCode::QueryParseError, "Expected document object")),
        }
    }
}

impl MongoClient for MongoConnection {
    fn id(&self) -> &ConnectionId { &self.id }

    fn ping(&self) -> Result<()> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async { let _ = self.client.list_database_names().await; Ok(()) })
    }

    fn list_databases(&self) -> Result<Vec<DatabaseInfo>> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            let databases = self.client.list_database_names().await.map_err(Error::from)?;
            Ok(databases.into_iter().map(|name| DatabaseInfo { name, size_bytes: 0, collection_count: 0, avg_collection_size: 0, storage_size: 0, free_storage_size: 0, index_size: 0, data_size: 0 }).collect())
        })
    }

    fn list_collections(&self, db: &str) -> Result<Vec<CollectionInfo>> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            let database = self.client.database(db);
            let collections = database.list_collection_names().await.map_err(Error::from)?;
            Ok(collections.into_iter().map(|name| CollectionInfo { database: db.to_string(), name, collection_type: crate::explorer::CollectionType::Collection, document_count: 0, avg_doc_size: 0, index_count: 0, storage_size: 0, size: 0, modified: None, created: None }).collect())
        })
    }

    fn execute(&self, query: &str, options: QueryOptions) -> Result<QueryResult> {
        // 解析查询
        let parser = crate::query::MqlParser::new();
        let validation = parser.validate(query);

        if !validation.valid {
            return Err(Error::new(
                crate::error::ErrorCode::QueryParseError,
                validation.errors.iter()
                    .map(|e| e.message.clone())
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }

        let parsed = parser.parse(query)?;

        // 提取数据库和集合
        let db_name = parsed.database.clone().ok_or_else(||
            Error::new(crate::error::ErrorCode::QueryParseError, "Database not specified. Use db.collection.method() format"))?;
        let coll_name = parsed.collection.clone().ok_or_else(||
            Error::new(crate::error::ErrorCode::QueryParseError, "Collection not specified"))?;

        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            let database = self.client.database(&db_name);
            let collection: mongodb::Collection<Document> = database.collection(&coll_name);

            match parsed.query_type {
                QueryType::Find | QueryType::FindOne => {
                    let filter = Self::parse_json(&parsed.filter.clone().unwrap_or_default())?;
                    let mut cursor = collection.find(filter);

                    if let Some(limit) = parsed.limit.or(options.limit) {
                        cursor = cursor.limit(limit);
                    }
                    if let Some(skip) = parsed.skip.or(options.skip) {
                        cursor = cursor.skip(skip as u64);
                    }
                    if let Some(ref sort_json) = parsed.sort {
                        let sort_doc = Self::parse_json(sort_json)?;
                        cursor = cursor.sort(sort_doc);
                    }

                    let is_one = matches!(parsed.query_type, QueryType::FindOne);
                    if is_one {
                        cursor = cursor.limit(1);
                    }

                    // 执行查询并收集结果
                    let mut cursor = cursor.await
                        .map_err(|e| Error::new(crate::error::ErrorCode::QueryExecutionError, e.to_string()))?;
                    let mut results: Vec<Document> = Vec::new();
                    while let Some(result) = cursor.next().await {
                        if let Ok(doc) = result {
                            results.push(doc);
                        }
                    }

                    let count = results.len() as i64;
                    let docs: Vec<String> = results.iter()
                        .map(|d| serde_json::to_string_pretty(d).unwrap_or_default())
                        .collect();

                    Ok(QueryResult {
                        documents: docs,
                        total_count: Some(count),
                        execution_time_ms: 0,
                        cursor_id: None,
                        has_more: false,
                        warnings: vec![],
                        stats: QueryStats::default(),
                    })
                }
                QueryType::Count => {
                    let filter = Self::parse_json(&parsed.filter.clone().unwrap_or_default())?;
                    let count = collection.count_documents(filter).await
                        .map_err(|e| Error::new(crate::error::ErrorCode::QueryExecutionError, e.to_string()))?;

                    Ok(QueryResult {
                        documents: vec![format!("{{ \"count\": {} }}", count)],
                        total_count: Some(count as i64),
                        execution_time_ms: 0,
                        cursor_id: None,
                        has_more: false,
                        warnings: vec![],
                        stats: QueryStats::default(),
                    })
                }
                QueryType::Aggregate => {
                    let pipeline_json = parsed.pipeline.as_ref()
                        .and_then(|p| p.first())
                        .cloned()
                        .unwrap_or_else(|| "[]".to_string());

                    // 解析 pipeline JSON
                    let pipeline: Vec<Document> = if let Ok(arr) = serde_json::from_str::<Vec<Document>>(&pipeline_json) {
                        arr
                    } else if let Ok(doc) = serde_json::from_str::<Document>(&pipeline_json) {
                        vec![doc]
                    } else {
                        return Err(Error::new(crate::error::ErrorCode::QueryParseError, "Invalid pipeline"));
                    };

                    let cursor = collection.aggregate(pipeline).await
                        .map_err(|e| Error::new(crate::error::ErrorCode::QueryExecutionError, e.to_string()))?;

                    // 执行聚合并收集结果
                    let mut cursor = cursor;
                    let mut results: Vec<Document> = Vec::new();
                    while let Some(result) = cursor.next().await {
                        if let Ok(doc) = result {
                            results.push(doc);
                        }
                    }

                    let count = results.len() as i64;
                    let docs: Vec<String> = results.iter()
                        .map(|d| serde_json::to_string_pretty(d).unwrap_or_default())
                        .collect();

                    Ok(QueryResult {
                        documents: docs,
                        total_count: Some(count),
                        execution_time_ms: 0,
                        cursor_id: None,
                        has_more: false,
                        warnings: vec![],
                        stats: QueryStats::default(),
                    })
                }
                _ => {
                    Ok(QueryResult {
                        documents: vec![format!(r#"{{"query_type": {:?}, "status": "not fully implemented"}})"#, parsed.query_type)],
                        total_count: Some(1),
                        execution_time_ms: 0,
                        cursor_id: None,
                        has_more: false,
                        warnings: vec!["Only find, count, and aggregate are fully implemented".to_string()],
                        stats: QueryStats::default(),
                    })
                }
            }
        })
    }

    fn aggregate(&self, _db: &str, _collection: &str, _pipeline: Vec<Document>, _options: AggregateOptions) -> Result<QueryResult> {
        Ok(QueryResult::default())
    }

    fn insert(&self, _database: &str, _collection: &str, _documents: Vec<Document>) -> Result<InsertResult> {
        Err(Error::new(crate::error::ErrorCode::QueryExecutionError, "Insert not implemented"))
    }

    fn update(&self, _database: &str, _collection: &str, _filter: Document, _update: Document, _many: bool) -> Result<UpdateResult> {
        Err(Error::new(crate::error::ErrorCode::QueryExecutionError, "Update not implemented"))
    }

    fn delete(&self, _database: &str, _collection: &str, _filter: Document, _many: bool) -> Result<DeleteResult> {
        Err(Error::new(crate::error::ErrorCode::QueryExecutionError, "Delete not implemented"))
    }

    fn get_stats(&self, database: &str, collection: &str) -> Result<crate::explorer::CollectionStats> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            let coll: mongodb::Collection<Document> = self.database(database).collection(collection);
            let count = coll.estimated_document_count().await.map_err(Error::from)?;
            Ok(crate::explorer::CollectionStats {
                name: collection.to_string(),
                database: database.to_string(),
                collection_type: crate::explorer::CollectionType::Collection,
                document_count: count as i64,
                size: 0,
                storage_size: 0,
                index_size: 0,
                free_storage_size: 0,
                index_count: 0,
                avg_doc_size: 0,
                compression_ratio: 0.0,
                fragmentation_size: 0,
                modified: None,
            })
        })
    }

    fn list_indexes(&self, _database: &str, _collection: &str) -> Result<Vec<IndexInfo>> {
        Ok(vec![])
    }
}