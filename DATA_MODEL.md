# MongoDB TUI 客户端数据模型文档

本文档定义 mongot 项目中使用的所有核心数据结构。

## 1 连接配置模型

### 1.1 连接配置

```rust
// mongot-core/src/connection/config.rs

/// MongoDB 连接配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    /// 连接唯一 ID (UUID)
    pub id: ConnectionId,

    /// 连接显示名称
    pub name: String,

    /// 连接类型
    #[serde(rename = "type")]
    pub conn_type: ConnectionType,

    /// 主机地址 (IP 或域名)
    pub host: String,

    /// 端口号 (默认 27017)
    pub port: u16,

    /// 数据库名称 (用于认证)
    pub auth_database: Option<String>,

    /// 连接选项
    pub options: ConnectionOptions,

    /// 创建时间
    pub created_at: DateTime<Utc>,

    /// 最后使用时间
    pub last_used_at: Option<DateTime<Utc>>,
}

impl ConnectionConfig {
    pub fn new(name: String, host: String, port: u16) -> Self;

    /// 从 MongoDB URI 解析
    pub fn from_uri(uri: &str) -> Result<Self, ConfigError>;

    /// 转换为 MongoDB URI
    pub fn to_uri(&self, password: &str) -> String;
}

/// 连接类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionType {
    /// 标准连接
    Standard,
    ///Replica 集
    ReplicaSet,
    /// MongoDB Atlas
    Atlas,
}

/// 连接选项
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConnectionOptions {
    /// 是否使用 TLS/SSL
    pub tls: Option<bool>,

    /// TLS 证书文件路径
    pub tls_ca_file: Option<PathBuf>,

    /// TLS 证书密钥文件路径
    pub tls_certificate_key_file: Option<PathBuf>,

    /// 跳过 TLS 证书验证 (仅用于测试)
    pub tls_insecure: Option<bool>,

    ///Replica 集名称
    pub replica_set: Option<String>,

    /// 读优先级
    pub read_preference: Option<ReadPreference>,

    /// 写concern
    pub write_concern: Option<WriteConcern>,

    /// 连接超时 (毫秒)
    pub connect_timeout_ms: Option<u64>,

    /// socket 超时 (毫秒)
    pub socket_timeout_ms: Option<u64>,

    /// 最大连接池大小
    pub max_pool_size: Option<u32>,

    /// 最小连接池大小
    pub min_pool_size: Option<u32>,

    /// 最大空闲时间 (毫秒)
    pub max_idle_time_ms: Option<u64>,

    /// 认证源
    pub auth_source: Option<String>,

    /// 压缩器
    pub compressors: Option<Vec<Compressor>>,
}

/// 读优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadPreference {
    Primary,
    PrimaryPreferred,
    Secondary,
    SecondaryPreferred,
    Nearest,
}

/// 压缩器
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Compressor {
    Snappy,
    Zlib,
    Zstd,
}

/// 连接元数据 (存储在配置文件中，不含密码)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionMeta {
    pub id: ConnectionId,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub auth_database: Option<String>,
    pub conn_type: ConnectionType,
    pub default_database: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub color: Option<String>,  // UI 显示颜色
}

/// 凭据 (存储在 Keychain 中)
#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}
```

### 1.2 连接状态

```rust
// 连接状态枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// 未连接
    Disconnected,
    /// 正在连接
    Connecting,
    /// 已连接
    Connected,
    /// 连接错误
    Error,
    /// 正在断开
    Disconnecting,
}

/// 连接 ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionId(pub Uuid);
```

## 2 数据浏览模型

### 2.1 数据库树

```rust
// mongot-core/src/explorer/tree.rs

/// 数据库树节点
#[derive(Debug, Clone)]
pub struct TreeNode {
    /// 节点 ID
    pub id: TreeNodeId,

    /// 节点类型
    pub node_type: TreeNodeType,

    /// 显示名称
    pub name: String,

    /// 父节点 ID
    pub parent_id: Option<TreeNodeId>,

    /// 子节点 (懒加载)
    pub children: Vec<TreeNodeId>,

    /// 元数据
    pub metadata: NodeMetadata,

    /// 是否展开
    pub expanded: bool,

    /// 是否加载
    pub loaded: bool,
}

/// 节点 ID
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeNodeId(pub String);

impl TreeNodeId {
    pub fn server(name: &str) -> Self;
    pub fn database(conn_id: &ConnectionId, name: &str) -> Self;
    pub fn collection(conn_id: &ConnectionId, db: &str, name: &str) -> Self;
}

/// 节点类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeNodeType {
    Server,
    Database,
    Collection,
    Index,
}

/// 节点元数据
#[derive(Debug, Clone, Default)]
pub struct NodeMetadata {
    /// 文档数量 (仅 Collection)
    pub document_count: Option<i64>,

    /// 集合大小 (字节)
    pub size_bytes: Option<i64>,

    /// 索引数量
    pub index_count: Option<i32>,

    /// 索引大小
    pub index_size_bytes: Option<i64>,

    /// 平均文档大小
    pub avg_doc_size: Option<i64>,

    /// 存储大小
    pub storage_size_bytes: Option<i64>,

    /// 最后修改时间
    pub modified_at: Option<DateTime<Utc>>,
}

/// 数据库树
#[derive(Debug, Clone)]
pub struct DbTree {
    /// 所有节点
    nodes: HashMap<TreeNodeId, TreeNode>,

    /// 根节点 (服务器)
    root: TreeNodeId,
}

impl DbTree {
    pub fn new() -> Self;
    pub fn add_node(&mut self, node: TreeNode);
    pub fn remove_node(&mut self, id: &TreeNodeId);
    pub fn get_node(&self, id: &TreeNodeId) -> Option<&TreeNode>;
    pub fn get_children(&self, id: &TreeNodeId) -> Vec<&TreeNode>;
    pub fn toggle_expand(&mut self, id: &TreeNodeId);
}
```

### 2.2 数据库信息

```rust
/// 数据库信息
#[derive(Debug, Clone)]
pub struct DatabaseInfo {
    /// 数据库名称
    pub name: String,

    /// 数据库大小 (字节)
    pub size_bytes: i64,

    /// 集合数量
    pub collection_count: i64,

    /// 平均集合大小
    pub avg_collection_size: i64,

    /// 存储大小
    pub storage_size: i64,

    /// 可用大小
    pub free_storage_size: i64,

    /// 索引大小
    pub index_size: i64,

    /// 数据大小
    pub data_size: i64,
}

/// 集合信息
#[derive(Debug, Clone)]
pub struct CollectionInfo {
    /// 数据库名称
    pub database: String,

    /// 集合名称
    pub name: String,

    /// 集合类型 (collection, view, timeseries)
    pub collection_type: CollectionType,

    /// 文档数量
    pub document_count: i64,

    /// 平均文档大小
    pub avg_doc_size: i64,

    /// 索引数量
    pub index_count: i32,

    /// 存储大小
    pub storage_size: i64,

    /// 压缩前大小
    pub size: i64,

    /// 最后修改时间
    pub modified: Option<DateTime<Utc>>,

    /// 创建时间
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
```

### 2.3 索引信息

```rust
// 索引信息
#[derive(Debug, Clone)]
pub struct IndexInfo {
    /// 索引名称
    pub name: String,

    /// 索引键
    pub keys: Vec<IndexKey>,

    /// 是否唯一
    pub unique: bool,

    /// 是否稀疏
    pub sparse: bool,

    /// 是否 TTL
    pub ttl: Option<i64>,

    /// 索引版本
    pub version: i32,

    /// 索引类型
    pub index_type: IndexType,

    /// 创建时间
    pub created: Option<DateTime<Utc>>,

    /// 部分过滤表达式
    pub partial_filter_expression: Option<String>,
}

/// 索引键
#[derive(Debug, Clone)]
pub struct IndexKey {
    /// 字段名
    pub field: String,

    /// 排序方向
    pub order: SortOrder,
}

/// 索引类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    /// 普通索引
    Normal,
    /// 唯一索引
    Unique,
    /// 文本索引
    Text,
    /// 地理空间索引
    Geospatial,
    /// 哈希索引
    Hash,
    /// TTL 索引
    Ttl,
    /// 复合索引
    Compound,
}
```

## 3 查询模型

### 3.1 查询配置

```rust
// mongot-core/src/query/executor.rs

/// 查询选项
#[derive(Debug, Clone)]
pub struct QueryOptions {
    /// 批次大小
    pub batch_size: Option<i32>,

    /// 跳过数量
    pub skip: Option<i64>,

    /// 限制数量
    pub limit: Option<i64>,

    /// 排序
    pub sort: Option<Document>,

    /// 投影
    pub projection: Option<Document>,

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorType {
    /// 非 tailable 游标
    #[default]
    NonTailable,
    /// Tailable 游标
    Tailable,
    /// Tailable 游标 (await)
    TailableAwait,
}

/// 聚合选项
#[derive(Debug, Clone)]
pub struct AggregateOptions {
    /// 批次大小
    pub batch_size: Option<i32>,

    /// 最大执行时间
    pub max_time_ms: Option<i64>,

    /// 允许磁盘使用
    pub allow_disk_use: bool,

    /// 注释
    pub comment: Option<String>,

    /// 游标类型
    pub cursor_type: CursorType,
}
```

### 3.2 查询结果

```rust
/// 查询结果
#[derive(Debug, Clone)]
pub struct QueryResult {
    /// 文档列表
    pub documents: Vec<Document>,

    /// 总文档数 (如果可用)
    pub total_count: Option<i64>,

    /// 执行时间 (毫秒)
    pub execution_time_ms: u64,

    /// 游标 ID (用于分页)
    pub cursor_id: Option<i64>,

    /// 是否还有更多
    pub has_more: bool,

    /// 警告信息
    pub warnings: Vec<String>,

    /// 查询统计
    pub stats: QueryStats,
}

/// 查询统计
#[derive(Debug, Clone, Default)]
pub struct QueryStats {
    /// 扫描的文档数
    pub documents_scanned: i64,

    /// 返回的文档数
    pub documents_returned: i64,

    /// 使用的索引
    pub index_used: Option<String>,

    /// 查询阶段
    pub stage: Option<String>,

    /// 内存使用 (字节)
    pub memory_used: Option<i64>,

    /// 是否使用磁盘
    pub used_disk: bool,
}

/// 解释结果
#[derive(Debug, Clone)]
pub struct ExplainResult {
    /// 查询计划
    pub query_planner: QueryPlanner,

    /// 执行统计
    pub execution_stats: ExecutionStats,

    /// MongoDB 版本
    pub server_version: String,
}

/// 查询计划
#[derive(Debug, Clone)]
pub struct QueryPlanner {
    /// 计划的查询
    pub query_plan: QueryPlan,

    /// winning 计划
    pub winning_plan: serde_json::Value,

    /// losing 计划 (如果有)
    pub losing_plans: Vec<serde_json::Value>,
}

/// 查询计划
#[derive(Debug, Clone)]
pub struct QueryPlan {
    /// 阶段
    pub stage: String,

    /// 输入阶段
    pub input_stage: Option<Box<QueryPlan>>,

    /// 索引使用
    pub index_name: Option<String>,

    /// 扫描方向
    pub direction: Option<String>,

    /// 索引边界
    pub index_bounds: Option<serde_json::Value>,
}

/// 执行统计
#[derive(Debug, Clone)]
pub struct ExecutionStats {
    /// 执行时间 (毫秒)
    pub execution_time_ms: i64,

    /// 扫描的文档数
    pub total_docs_examined: i64,

    /// 返回的文档数
    pub total_docs_returned: i64,

    /// 阶段执行统计
    pub stages: Vec<StageStats>,
}

/// 阶段统计
#[derive(Debug, Clone)]
pub struct StageStats {
    /// 阶段类型
    pub stage_type: String,

    /// 扫描的文档数
    pub docs_examined: i64,

    /// 返回的文档数
    pub docs_returned: i64,

    /// 阶段消耗时间
    pub time_ms: i64,

    /// 子阶段
    pub children: Vec<StageStats>,
}
```

### 3.3 解析结果

```rust
/// 解析后的 MQL 查询
#[derive(Debug, Clone)]
pub struct ParsedQuery {
    /// 查询类型
    pub query_type: QueryType,

    /// 目标数据库
    pub database: Option<String>,

    /// 目标集合
    pub collection: Option<String>,

    /// 查询条件
    pub filter: Option<Document>,

    /// 更新文档 (用于 update)
    pub update: Option<Document>,

    /// 插入文档 (用于 insert)
    pub document: Option<Document>,

    /// 聚合管道
    pub pipeline: Vec<Document>,

    /// 选项
    pub options: QueryOptions,

    /// 原始文本
    pub raw: String,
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
```

## 4 语法高亮模型

### 4.1 高亮片段

```rust
// mongot-core/src/query/highlighter.rs

/// 高亮片段
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightedSpan {
    /// 起始位置
    pub start: usize,

    /// 结束位置
    pub end: usize,

    /// 样式
    pub style: HighlightStyle,
}

/// 高亮样式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HighlightStyle {
    /// 关键字
    Keyword,
    /// 字符串
    String,
    /// 数字
    Number,
    /// 注释
    Comment,
    /// 运算符
    Operator,
    /// 变量
    Variable,
    /// 函数
    Function,
    /// 对象 (如 ObjectId, ISODate)
    Object,
    /// 属性
    Property,
    /// 错误
    Error,
    /// 正常文本 (默认)
    #[default]
    Plain,
}
```

### 4.2 自动补全

```rust
/// 补全项
#[derive(Debug, Clone)]
pub struct Completion {
    /// 补全文本
    pub text: String,

    /// 显示文本 (带描述)
    pub display_text: String,

    /// 补全类型
    pub completion_type: CompletionType,

    /// 起始位置 (用于替换)
    pub start: usize,

    /// 结束位置
    pub end: usize,

    /// 优先级 (越高越靠前)
    pub priority: i32,
}

/// 补全类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionType {
    /// 关键字
    Keyword,
    /// 集合名
    Collection,
    /// 字段名
    Field,
    /// 函数
    Function,
    /// 模板
    Template,
    /// 历史记录
    History,
}
```

## 5 配置存储模型

### 5.1 应用配置

```rust
// mongot-core/src/config/store.rs

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 应用版本
    pub version: String,

    /// 用户配置
    pub user: UserConfig,

    /// 全局设置
    pub settings: GlobalSettings,

    /// 查询模板
    pub templates: Vec<QueryTemplate>,

    /// 查询历史配置
    pub history_config: HistoryConfig,
}

/// 用户配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    /// 用户名
    pub username: Option<String>,

    /// 主题
    pub theme: String,

    /// 语言
    pub language: String,

    /// 自定义颜色
    pub colors: UserColors,
}

/// 用户颜色配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserColors {
    /// 连接颜色
    pub connections: HashMap<String, String>,
}

/// 全局设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    /// 默认分页大小
    pub default_page_size: u32,

    /// 最大分页大小
    pub max_page_size: u32,

    /// 查询超时 (秒)
    pub query_timeout: u64,

    /// 默认批量大小
    pub default_batch_size: u32,

    /// 自动保存
    pub auto_save: bool,

    /// 自动保存间隔 (秒)
    pub auto_save_interval: u64,

    /// 历史记录最大条数
    pub max_history_entries: usize,

    /// 模板最大条数
    pub max_templates: usize,

    /// 日志级别
    pub log_level: String,
}
```

### 5.2 查询模板

```rust
/// 查询模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryTemplate {
    /// 模板 ID
    pub id: String,

    /// 模板名称
    pub name: String,

    /// 模板描述
    pub description: Option<String>,

    /// MQL 模板内容
    pub content: String,

    /// 变量定义
    pub variables: Vec<TemplateVariable>,

    /// 标签
    pub tags: Vec<String>,

    /// 创建时间
    pub created_at: DateTime<Utc>,

    /// 最后使用时间
    pub last_used_at: Option<DateTime<Utc>>,

    /// 使用次数
    pub usage_count: u32,

    /// 是否收藏
    pub favorited: bool,
}

/// 模板变量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateVariable {
    /// 变量名
    pub name: String,

    /// 默认值
    pub default_value: Option<String>,

    /// 变量类型
    pub var_type: VariableType,

    /// 可选值列表
    pub options: Option<Vec<String>>,
}

/// 变量类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VariableType {
    String,
    Number,
    Boolean,
    Collection,
    Field,
}
```

### 5.3 查询历史

```rust
/// 历史记录条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// 唯一 ID
    pub id: String,

    /// 查询内容
    pub query: String,

    /// 目标数据库
    pub database: Option<String>,

    /// 目标集合
    pub collection: Option<String>,

    /// 执行时间
    pub executed_at: DateTime<Utc>,

    /// 执行时长 (毫秒)
    pub duration_ms: u64,

    /// 是否成功
    pub success: bool,

    /// 错误信息 (如果有)
    pub error: Option<String>,

    /// 返回文档数
    pub document_count: Option<i64>,
}

/// 历史配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryConfig {
    /// 最大条目数
    pub max_entries: usize,

    /// 自动清理天数
    pub retention_days: u32,

    /// 记录失败查询
    pub record_failures: bool,
}
```

## 6 CRUD 操作模型

### 6.1 插入结果

```rust
/// 插入结果
#[derive(Debug, Clone)]
pub struct InsertResult {
    /// 插入的文档 ID
    pub inserted_ids: Vec<Bson>,

    /// 插入数量
    pub inserted_count: i64,

    /// 写入确认
    pub write_concern: Option<WriteConcernError>,
}
```

### 6.2 更新结果

```rust
/// 更新结果
#[derive(Debug, Clone)]
pub struct UpdateResult {
    /// 匹配的文档数
    pub matched_count: i64,

    /// 修改的文档数
    pub modified_count: i64,

    /// Upserted 文档 ID (如果有)
    pub upserted_id: Option<Bson>,

    /// Upserted 数量
    pub upserted_count: i64,

    /// 写入确认
    pub write_concern: Option<WriteConcernError>,
}
```

### 6.3 删除结果

```rust
/// 删除结果
#[derive(Debug, Clone)]
pub struct DeleteResult {
    /// 删除的文档数
    pub deleted_count: i64,

    /// 写入确认
    pub write_concern: Option<WriteConcernError>,
}
```

## 7 UI 状态模型

### 7.1 分页信息

```rust
// mongot/src/app.rs

/// 分页信息
#[derive(Debug, Clone)]
pub struct Pagination {
    /// 当前页码 (从 1 开始)
    pub current_page: u32,

    /// 每页数量
    pub page_size: u32,

    /// 总文档数
    pub total_count: Option<i64>,

    /// 总页数
    pub total_pages: Option<u32>,

    /// 偏移量
    pub offset: u64,
}

impl Pagination {
    pub fn new(page: u32, page_size: u32) -> Self;
    pub fn next_page(&self) -> Self;
    pub fn prev_page(&self) -> Self;
    pub fn first_page(&self) -> Self;
    pub fn last_page(&self, total: i64) -> Self;
}
```

### 7.2 视图模式

```rust
/// 视图模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// 表格视图
    #[default]
    Table,
    /// JSON 视图
    Json,
    /// 树形视图
    Tree,
}

/// 标签页
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Query,
    Browse,
    Indexes,
    Stats,
    Aggregate,
}

/// 焦点区域
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusArea {
    #[default]
    Sidebar,
    Editor,
    Result,
    Status,
}
```

### 7.3 主题

```rust
/// 主题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    /// 主题名称
    pub name: String,

    /// 是否暗色主题
    pub is_dark: bool,

    /// 颜色定义
    pub colors: ThemeColors,
}

/// 主题颜色
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    /// 背景色
    pub background: String,

    /// 前景色 (文字)
    pub foreground: String,

    /// 当前选中行
    pub selection: String,

    /// 高亮色
    pub highlight: String,

    /// 错误色
    pub error: String,

    /// 成功色
    pub success: String,

    /// 警告色
    pub warning: String,

    /// 提示色
    pub info: String,

    /// 边框色
    pub border: String,

    /// 侧边栏背景
    pub sidebar_bg: String,

    /// 编辑器背景
    pub editor_bg: String,

    /// 状态栏背景
    pub status_bg: String,

    /// 关键字颜色
    pub keyword: String,

    /// 字符串颜色
    pub string: String,

    /// 数字颜色
    pub number: String,

    /// 注释颜色
    pub comment: String,

    /// 运算符颜色
    pub operator: String,
}

/// 内置主题
pub struct BuiltinThemes;

impl BuiltinThemes {
    pub fn dark() -> Theme;
    pub fn light() -> Theme;
}
```

## 8 统计模型

### 8.1 集合统计

```rust
/// 集合统计
#[derive(Debug, Clone)]
pub struct CollectionStats {
    /// 集合名称
    pub name: String,

    /// 数据库名称
    pub database: String,

    /// 集合类型
    pub collection_type: CollectionType,

    /// 文档数量
    pub document_count: i64,

    /// 集合大小 (字节)
    pub size: i64,

    /// 存储大小
    pub storage_size: i64,

    /// 索引大小
    pub index_size: i64,

    /// 空闲存储
    pub free_storage_size: i64,

    /// 索引数量
    pub index_count: i32,

    /// 平均文档大小
    pub avg_doc_size: i64,

    /// 压缩比
    pub compression_ratio: f64,

    /// 碎片大小
    pub fragmentation_size: i64,

    /// 最后修改时间
    pub modified: Option<DateTime<Utc>>,
}
```

## 9 错误模型

### 9.1 错误类型

```rust
// mongot-core/src/error.rs

/// 错误结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MongotError {
    /// 错误代码
    pub code: ErrorCode,

    /// 错误消息
    pub message: String,

    /// 原始错误 (可选)
    pub source: Option<String>,

    /// 错误上下文
    pub context: HashMap<String, String>,

    /// 是否可重试
    pub retryable: bool,
}

/// 错误代码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    // 连接错误 (1000-1999)
    ConnectionFailed,
    ConnectionTimeout,
    AuthenticationFailed,
    PoolExhausted,
    TlsError,

    // 查询错误 (2000-2999)
    QueryParseError,
    QueryExecutionError,
    QueryTimeout,
    PermissionDenied,

    // 配置错误 (3000-3999)
    ConfigNotFound,
    ConfigParseError,
    ConfigPermissionDenied,
    KeychainError,

    // UI 错误 (4000-4999)
    RenderError,
    InputError,
}

impl MongotError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self;
    pub fn with_source(code: ErrorCode, message: impl Into<String>, source: impl Into<String>) -> Self;
    pub fn retryable(&self) -> bool;
}
```

---

*本文档最后更新于 2026 年 4 月，与 ARCH.md 同步维护。*