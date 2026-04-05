# MongoDB TUI 客户端架构文档

本文档定义了 mongot 项目的技术架构，基于 PRD.md 的产品需求。

## 1 系统架构概览

```
┌──────────────────────────────────────────────────────────────────────────┐
│                                mongot                                     │
├──────────────────────────────────────────────────────────────────────────┤
│                                                                           │
│  ┌────────────────────────────────────────────────────────────────────┐  │
│  │                        mongot (二进制入口)                         │  │
│  │                                                                     │  │
│  │    ┌─────────────────────┐    ┌─────────────────────────────────┐  │  │
│  │    │     CLI 模式        │    │       TUI 模式                   │  │  │
│  │    │                     │    │                                  │  │  │
│  │    │  --query "..."      │    │    交互式终端用户界面             │  │  │
│  │    │  --list-databases   │    │                                  │  │  │
│  │    │  --export file      │    │    • 侧边栏 (连接树)             │  │  │
│  │    └─────────────────────┘    │    • 编辑器 (查询输入)           │  │  │
│  │                                │    • 结果区 (表格/JSON)          │  │  │
│  │                                │    • 状态栏                      │  │  │
│  │                                └─────────────────────────────────┘  │
│  └────────────────────────────────────────────────────────────────────┘  │
│                                    │                                      │
│                                    ▼                                      │
│  ┌────────────────────────────────────────────────────────────────────┐  │
│  │                         mongot-core (核心库)                        │  │
│  │                                                                      │  │
│  │  ┌───────────────────────────────────────────────────────────────┐  │  │
│  │  │                        公共 API 层                              │  │  │
│  │  │                                                                │  │  │
│  │  │   pub trait MongoClient {                                      │  │  │
│  │  │       fn connect(config: &ConnectionConfig) -> Result<Self>   │  │  │
│  │  │       fn list_databases() -> Result<Vec<DatabaseInfo>>        │  │  │
│  │  │       fn execute(&self, query: &str) -> Result<QueryResult>   │  │  │
│  │  │       // ...                                                   │  │  │
│  │  │   }                                                            │  │  │
│  │  └───────────────────────────────────────────────────────────────┘  │  │
│  │                                    │                                  │  │
│  │                                    ▼                                  │  │
│  │  ┌──────────────┐  ┌─────────────┐  ┌────────────┐  ┌───────────┐  │  │
│  │  │  连接管理     │  │  数据库浏览  │  │  查询引擎   │  │ 配置存储  │  │  │
│  │  │              │  │             │  │            │  │           │  │  │
│  │  │ Connection   │  │ Explorer    │  │ Query      │  │ Config    │  │  │
│  │  │ Manager      │  │             │  │ Engine     │  │ Store     │  │  │
│  │  │              │  │ - 树遍历     │  │            │  │           │  │  │
│  │  │ - 连接池     │  │ - 元数据     │  │ - 语法解析  │  │ - TOML   │  │  │
│  │  │ - 重试       │  │ - 统计       │  │ - 语法高亮  │  │ - 模板    │  │  │
│  │  │ - Keychain   │  │ - 索引       │  │ - 自动补全  │  │ - 历史    │  │  │
│  │  └──────────────┘  └─────────────┘  └────────────┘  └───────────┘  │  │
│  │                                                                      │  │
│  │  ┌──────────────┐  ┌─────────────┐                                 │  │
│  │  │  结果处理     │  │  数据导入导出│                                 │  │
│  │  │              │  │             │                                 │  │
│  │  │ Result       │  │ Import      │                                 │  │
│  │  │ Handler      │  │ Export      │                                 │  │
│  │  │              │  │             │                                 │  │
│  │  │ - 分页       │  │ - JSON      │                                 │  │
│  │  │ - 格式化     │  │ - CSV       │                                 │  │
│  │  │ - 类型转换   │  │ - MongoDump │                                 │  │
│  │  └──────────────┘  └─────────────┘                                 │  │
│  └────────────────────────────────────────────────────────────────────┘  │
│                                    │                                      │
│                                    ▼                                      │
│  ┌────────────────────────────────────────────────────────────────────┐  │
│  │                         外部依赖                                    │  │
│  │                                                                      │  │
│  │   mongodb (驱动)  │  tokio (异步)  │  ratatui (TUI)  │  keyring    │  │
│  └────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────┘
```

## 2 工作空间结构

```
mongot/
├── Cargo.toml                    # 工作空间配置
├── Cargo.lock
├── README.md
├── LICENSE
├── CHANGELOG.md
├── docs/
│   ├── ARCH.md                   # 本文档
│   ├── DATA_MODEL.md             # 数据模型文档
│   └── designs/                  # 设计文档
│
├── mongot-core/                  # 核心库 (可独立发布)
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs                # 公共 API 导出
│   │   ├── error.rs              # 错误类型定义
│   │   ├── client.rs              # MongoClient trait + 实现
│   │   ├── connection/
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs         # 连接管理器
│   │   │   ├── pool.rs            # 连接池
│   │   │   └── config.rs          # 连接配置
│   │   ├── explorer/
│   │   │   ├── mod.rs
│   │   │   ├── tree.rs            # 数据库树遍历
│   │   │   ├── metadata.rs        # 元数据获取
│   │   │   └── stats.rs           # 统计信息
│   │   ├── query/
│   │   │   ├── mod.rs
│   │   │   ├── parser.rs          # MQL 解析
│   │   │   ├── executor.rs        # 查询执行器
│   │   │   ├── highlighter.rs     # 语法高亮
│   │   │   └── autocomplete.rs    # 自动补全
│   │   ├── config/
│   │   │   ├── mod.rs
│   │   │   ├── store.rs           # 配置存储
│   │   │   ├── template.rs        # 查询模板
│   │   │   └── history.rs         # 查询历史
│   │   └── result/
│   │       ├── mod.rs
│   │       ├── handler.rs         # 结果处理
│   │       └── formatter.rs       # 格式化
│   └── tests/                     # 集成测试
│       ├── integration/
│       │   └── mock_mongo.rs
│       └── fixtures/
│
└── mongot/                       # TUI 应用 (二进制)
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs                # 入口点
    │   ├── app.rs                 # App 状态管理
    │   ├── ui/
    │   │   ├── mod.rs
    │   │   ├── layout.rs          # 布局定义
    │   │   ├── sidebar.rs         # 侧边栏组件
    │   │   ├── editor.rs          # 查询编辑器
    │   │   ├── result.rs          # 结果展示
    │   │   ├── status.rs          # 状态栏
    │   │   └── help.rs            # 帮助面板
    │   ├── commands/
    │   │   ├── mod.rs
    │   │   ├── connection.rs      # 连接相关命令
    │   │   ├── query.rs           # 查询命令
    │   │   └── navigation.rs      # 导航命令
    │   └── keymap.rs              # 键盘映射
    └── tests/                     # UI 测试
```

## 3 模块接口设计

### 3.1 核心库公共 API (mongot-core)

```rust
// src/client.rs

/// MongoDB 客户端 trait - 抽象数据库操作
pub trait MongoClient: Send + Sync {
    /// 连接到 MongoDB 服务器
    fn connect(config: &ConnectionConfig) -> Result<Self>
    where
        Self: Sized;

    /// 测试连接是否有效
    fn ping(&self) -> Result<()>;

    /// 列出所有数据库
    fn list_databases(&self) -> Result<Vec<DatabaseInfo>>;

    /// 获取数据库中的集合列表
    fn list_collections(&self, db: &str) -> Result<Vec<CollectionInfo>>;

    /// 执行查询
    fn execute(&self, query: &str, options: QueryOptions) -> Result<QueryResult>;

    /// 执行聚合管道
    fn aggregate(&self, pipeline: &[Document], options: AggregateOptions) -> Result<QueryResult>;

    /// 插入文档
    fn insert(&self, database: &str, collection: &str, documents: Vec<Document>) -> Result<InsertResult>;

    /// 更新文档
    fn update(&self, database: &str, collection: &str, filter: Document, update: Document) -> Result<UpdateResult>;

    /// 删除文档
    fn delete(&self, database: &str, collection: &str, filter: Document) -> Result<DeleteResult>;

    /// 获取集合统计信息
    fn get_stats(&self, database: &str, collection: &str) -> Result<CollectionStats>;

    /// 获取索引信息
    fn list_indexes(&self, database: &str, collection: &str) -> Result<Vec<IndexInfo>>;

    /// 断开连接
    fn disconnect(&self) -> Result<()>;
}

/// 默认实现 - 使用 mongodb crate
pub struct MongoConnection {
    client: Client,
    config: ConnectionConfig,
}
```

### 3.2 连接管理模块

```rust
// src/connection/manager.rs

/// 连接管理器 - 管理多个 MongoDB 连接
pub struct ConnectionManager {
    /// 活跃连接池
    pools: HashMap<ConnectionId, ConnectionPool>,

    /// 连接配置存储
    config_store: Arc<dyn ConfigStorage>,

    /// Keychain 用于安全存储凭据
    keychain: Arc<dyn KeychainAdapter>,
}

impl ConnectionManager {
    /// 创建新连接
    pub async fn connect(&mut self, config: &ConnectionConfig) -> Result<ConnectionId>;

    /// 断开连接
    pub async fn disconnect(&mut self, id: &ConnectionId) -> Result<()>;

    /// 获取连接或从池中获取
    pub async fn get_connection(&self, id: &ConnectionId) -> Result<Arc<MongoConnection>>;

    /// 测试连接
    pub async fn test_connection(config: &ConnectionConfig) -> Result<()>;
}

/// 连接池
pub struct ConnectionPool {
    /// 连接池大小
    max_size: usize,

    /// 活跃连接
    active: Vec<Client>,

    /// 等待连接的 channel
    waiters: Sender<Client>,
}
```

### 3.3 查询引擎模块

```rust
// src/query/executor.rs

/// 查询执行器
pub struct QueryExecutor {
    client: Arc<MongoConnection>,
    timeout: Duration,
    batch_size: usize,
}

impl QueryExecutor {
    /// 执行 MQL 字符串
    pub fn execute(&self, query: &str) -> Result<QueryResult>;

    /// 解析 MQL 为执行计划 (不执行)
    pub fn explain(&self, query: &str) -> Result<ExplainResult>;

    /// 取消正在执行的查询
    pub fn cancel(&self, query_id: QueryId);
}

/// MQL 语法分析器
pub struct MqlParser {
    keywords: HashSet<&'static str>,
}

impl MqlParser {
    /// 解析 MQL 字符串
    pub fn parse(&self, input: &str) -> Result<ParsedQuery>;

    /// 验证语法
    pub fn validate(&self, input: &str) -> ValidationResult;
}

/// 语法高亮生成器
pub struct SyntaxHighlighter {
    theme: Theme,
}

impl SyntaxHighlighter {
    /// 生成高亮后的文本片段
    pub fn highlight(&self, input: &str) -> Vec<HighlightedSpan>;
}

/// 自动补全引擎
pub struct Autocompleter {
    client: Arc<MongoConnection>,
    keywords: Vec<&'static str>,
}

impl Autocompleter {
    /// 获取补全建议
    pub fn get_suggestions(&self, input: &str, cursor_pos: usize) -> Vec<Completion>;
}
```

### 3.4 配置存储模块

```rust
// src/config/store.rs

/// 配置存储 trait
pub trait ConfigStorage: Send + Sync {
    /// 加载配置
    fn load(&self) -> Result<AppConfig>;

    /// 保存配置
    fn save(&self, config: &AppConfig) -> Result<()>;

    /// 获取连接配置列表
    fn list_connections(&self) -> Result<Vec<ConnectionMeta>>;

    /// 保存连接配置
    fn save_connection(&self, meta: &ConnectionMeta, credentials: &Credentials) -> Result<()>;

    /// 删除连接配置
    fn delete_connection(&self, id: &str) -> Result<()>;
}

/// TOML 文件存储实现
pub struct TomlConfigStore {
    path: PathBuf,
}

impl TomlConfigStore {
    pub fn new(config_dir: PathBuf) -> Self;

    /// 备份当前配置
    pub fn backup(&self) -> Result<PathBuf>;
}

/// Keychain 适配器
pub trait KeychainAdapter: Send + Sync {
    fn get_password(&self, service: &str, account: &str) -> Result<Option<String>>;
    fn set_password(&self, service: &str, account: &str, password: &str) -> Result<()>;
    fn delete_password(&self, service: &str, account: &str) -> Result<()>;
}

/// macOS Keychain 实现
pub struct MacOSKeychain;

impl KeychainAdapter for MacOSKeychain {}

/// 查询模板管理器
pub struct TemplateManager {
    storage: Arc<dyn ConfigStorage>,
}

impl TemplateManager {
    pub fn list(&self) -> Result<Vec<QueryTemplate>>;

    pub fn save(&self, template: &QueryTemplate) -> Result<()>;

    pub fn delete(&self, id: &str) -> Result<()>;
}

/// 查询历史管理器
pub struct HistoryManager {
    storage: Arc<dyn ConfigStorage>,
    max_entries: usize,
}

impl HistoryManager {
    pub fn add(&self, entry: &HistoryEntry);

    pub fn list(&self, limit: usize) -> Vec<HistoryEntry>;

    pub fn search(&self, query: &str) -> Vec<HistoryEntry>;
}
```

## 4 状态管理设计

### 4.1 应用状态结构

```rust
// mongot/src/app.rs

/// 应用全局状态
pub struct AppState {
    /// 连接管理
    pub connection: ConnectionState,

    /// 导航状态 (当前选中的数据库/集合)
    pub navigation: NavigationState,

    /// 编辑器状态
    pub editor: EditorState,

    /// 查询结果状态
    pub result: ResultState,

    /// UI 状态
    pub ui: UIState,

    /// 主题
    pub theme: Theme,
}

/// 连接状态
pub struct ConnectionState {
    /// 所有已配置的连接
    pub connections: Vec<ConnectionMeta>,

    /// 当前活动的连接 ID
    pub active: Option<ConnectionId>,

    /// 连接状态
    pub status: ConnectionStatus,

    /// 连接错误信息
    pub error: Option<String>,
}

/// 导航状态
pub struct NavigationState {
    /// 树形数据结构
    pub tree: DbTree,

    /// 当前选中的节点路径
    pub selected_path: Vec<String>,

    /// 展开的节点
    pub expanded_nodes: HashSet<TreeNodeId>,
}

/// 编辑器状态
pub struct EditorState {
    /// 当前查询内容
    pub content: String,

    /// 光标位置
    pub cursor: CursorPosition,

    /// 撤销历史
    pub undo_stack: Vec<String>,

    /// 重做历史
    pub redo_stack: Vec<String>,

    /// 语法高亮片段
    pub highlights: Vec<HighlightedSpan>,

    /// 自动补全候选
    pub completions: Vec<Completion>,
}

/// 结果状态
pub struct ResultState {
    /// 查询结果
    pub documents: Vec<Document>,

    /// 分页信息
    pub pagination: Pagination,

    /// 视图模式
    pub view_mode: ViewMode,

    /// 错误信息
    pub error: Option<String>,

    /// 执行统计
    pub stats: QueryStats,
}

/// UI 状态
pub struct UIState {
    /// 当前激活的标签页
    pub active_tab: Tab,

    /// 焦点区域
    pub focus: FocusArea,

    /// 模态对话框
    pub modal: Option<Modal>,

    /// 帮助面板是否显示
    pub show_help: bool,

    /// 命令面板是否显示
    pub show_command_palette: bool,
}
```

### 4.2 状态迁移图

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                            应用状态机                                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   ┌─────────────┐      连接成功      ┌──────────────┐                      │
│   │  DISCONNECT │ ─────────────────▶ │ CONNECTING   │                      │
│   │  (初始)     │                    └──────┬───────┘                      │
│   └─────────────┘                           │                              │
│                                             │ 连接成功                     │
│                                             ▼                              │
│                                      ┌──────────────┐                       │
│                                      │ CONNECTED    │                       │
│                                      │ (就绪)        │                       │
│                                      └──────┬───────┘                       │
│                                             │                              │
│         ┌──────────────────────────────────┼────────────────────────────────┐│
│         │                                  │                                ││
│         ▼                                  ▼                                ││
│  ┌─────────────┐                    ┌──────────────┐                       ││
│  │  BROWSING   │  Ctrl+E / Enter    │  EXECUTING   │                       ││
│  │  (浏览数据)  │ ──────────────────▶ │  (执行查询)   │                       ││
│  └─────────────┘                    └──────┬───────┘                       ││
│         ▲                                  │                                ││
│         │                                  │ 完成/错误                      ││
│         │                                  ▼                                ││
│         │                           ┌──────────────┐                       ││
│         └───────────────────────────│   RESULT     │                       ││
│                                     │  (显示结果)   │                       ││
│                                     └──────────────┘                       ││
│                                                                             │
│  其他状态:                                                                  │
│  ─────────                                                                  │
│  • EDITING: 编辑查询中 (编辑器焦点)                                          │
│  • MODAL: 显示对话框 (连接配置/确认删除)                                     │
│  • HELP: 显示帮助面板                                                       │
│  • COMMAND: 显示命令面板                                                    │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## 5 错误处理设计

### 5.1 错误类型层次

```
Error (trait)
 │
 ├── MongotError (crate root)
 │    │
 │    ├── ConnectionError
 │    │    ├── ConnectionFailed { reason: String }
 │    │    ├── AuthenticationFailed { user: String }
 │    │    ├── Timeout { duration: Duration, operation: String }
 │    │    ├── PoolExhausted { max_size: usize }
 │    │    └── TlsError { message: String }
 │    │
 │    ├── QueryError
 │    │    ├── ParseError { message: String, position: Option<usize> }
 │    │    ├── ExecutionError { message: String, code: Option<i32> }
 │    │    ├── Timeout { query: String }
 │    │    └── PermissionDenied { operation: String }
 │    │
 │    ├── ConfigError
 │    │    ├── FileNotFound { path: PathBuf }
 │    │    ├── ParseError { path: PathBuf, message: String }
 │    │    ├── PermissionDenied { path: PathBuf }
 │    │    └── KeychainError { message: String }
 │    │
 │    └── UIError
 │         ├── RenderError { message: String }
 │         └── InputError { message: String }
```

### 5.2 错误处理策略

| 错误类型 | 用户可见性 | 重试策略 | 降级方案 |
|----------|------------|----------|----------|
| ConnectionFailed | 显示错误消息 + 重试按钮 | 指数退避 3 次 | 提示检查网络 |
| AuthenticationFailed | 明确提示凭据错误 | 不重试 | 引导重新输入 |
| Timeout | 显示超时时长 | 用户手动重试 | 显示部分结果 |
| ParseError | 高亮错误位置 | N/A | 阻止执行 |
| ConfigError | 显示配置问题 | N/A | 提示重新配置 |

## 6 并发模型

### 6.1 异步架构

```rust
// 使用 tokio 运行时处理异步操作

fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 创建 tokio 运行时
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create runtime");

    // 运行 TUI 应用
    runtime.block_on(async {
        run_app().await;
    });
}

// TUI 事件循环
async fn run_app() {
    // 主事件循环处理用户输入和后台任务
    loop {
        tokio::select! {
            // 用户输入事件
            event = next_input_event() => {
                handle_input(event).await;
            }

            // 后台查询任务
            Some(result) = query_channel.recv() => {
                // 更新结果状态
                app.update_result(result);
            }

            // 定时任务 (如自动保存)
            _ = tokio::time::sleep(Duration::from_secs(30)) => {
                save_state().await;
            }
        }
    }
}
```

### 6.2 查询执行流程

```
用户执行查询 (Ctrl+E)
       │
       ▼
┌──────────────────┐
│ 1. 获取连接      │ ──▶ 从连接池获取，或等待
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ 2. 解析 MQL      │ ──▶ 语法验证，生成执行计划
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ 3. 执行查询      │ ──▶ 异步执行，可取消
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ 4. 处理结果      │ ──▶ 分页、格式化
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ 5. 渲染到 UI    │
└──────────────────┘
```

## 7 插件化设计 (预留)

未来可以考虑支持插件化扩展：

```rust
/// 插件 trait
pub trait Plugin: Send + Sync {
    /// 插件名称
    fn name(&self) -> &str;

    /// 插件版本
    fn version(&self) -> &str;

    /// 初始化插件
    fn init(&self, app: &mut AppState) -> Result<()>;

    /// 处理命令
    fn handle_command(&self, cmd: &str) -> Option<CommandResult>;
}
```

## 8 构建和发布

### 8.1 CI/CD 流水线

```yaml
# .github/workflows/release.yml
name: Release

on:
  release:
    types: [created]

jobs:
  build:
    strategy:
      matrix:
        target:
          - x86_64-unknown-linux-gnu
          - x86_64-apple-darwin
          - aarch64-apple-darwin
          - x86_64-pc-windows-msvc

    runs-on: ${{ matrix.target == 'x86_64-pc-windows-msvc' && 'windows-latest' ||
             matrix.target == 'aarch64-apple-darwin' && 'macos-latest' || 'ubuntu-latest' }}

    steps:
      - uses: actions/checkout@v4

      - name: Install Linux dependencies
        if: matrix.target == 'x86_64-unknown-linux-gnu'
        run: |
          sudo apt-get update
          sudo apt-get install -y libsecret-1-dev

      - name: Build
        run: cargo build --release --locked

      - name: Package
        run: |
          # 创建发布包
          tar -czvf mongot-${{ matrix.target }}.tar.gz -C target/release mongot

      - name: Upload Release Asset
        uses: softprops/action-gh-release@v1
        with:
          files: mongot-${{ matrix.target }}.tar.gz
```

### 8.2 发布目标

| 平台 | 架构 | 包格式 |
|------|------|--------|
| Linux | x86_64, aarch64 | tar.gz, deb, rpm |
| macOS | x86_64, arm64 | tar.gz, brew |
| Windows | x86_64 | zip, exe |

## 9 安全性考虑

### 9.1 凭据管理

- 密码存储在 OS Keychain，不写入配置文件
- URI 中的密码在显示时mask
- 日志中不记录敏感信息

### 9.2 输入验证

- 连接参数在保存前验证格式
- MQL 查询进行语法检查
- 用户输入进行转义处理

### 9.3 权限控制

- 最小权限原则 - 只请求必要的 MongoDB 权限
- 操作日志记录 (可选)

## 10 性能优化

### 10.1 连接池

- 默认池大小: 5 个连接
- 最大等待时间: 30 秒
- 空闲连接超时: 5 分钟

### 10.2 结果处理

- 默认分页大小: 20 条
- 最大单次获取: 1000 条
- 大结果集使用游标流式处理

### 10.3 内存管理

- 结果缓存限制: 50MB
- 查询历史限制: 100 条
- 模板存储限制: 50 个

---

*本文档最后更新于 2026 年 4 月，与 PRD.md 同步维护。*