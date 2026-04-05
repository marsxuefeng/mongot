# 项目开发进度

> 最后更新: 2026-04-05

## 当前状态: 项目初始化完成 ✅

mongot 是一个 MongoDB TUI 客户端项目，已完成基础脚手架搭建。

---

## 已完成功能

### 1. 项目结构
- [x] Cargo workspace 配置 (mongot-core + mongot)
- [x] 依赖配置 (tokio, mongodb, ratatui, tracing)
- [x] 错误处理框架 (Error, ErrorCode)

### 2. 核心模块 (Scaffold 阶段)

| 模块 | 状态 | 说明 |
|------|------|------|
| `connection` | 🔶 部分 | ConnectionConfig, ConnectionId 已定义，连接逻辑需完善 |
| `explorer` | 🔶 部分 | DatabaseInfo, CollectionInfo, IndexInfo 结构已定义 |
| `query` | 🔶 部分 | QueryOptions, QueryExecutor 结构已定义 |
| `config` | 🔶 部分 | ConfigStorage trait, TomlConfigStore 已实现 |
| `result` | 🔶 部分 | InsertResult, UpdateResult, DeleteResult 已定义 |

### 3. 文档
- [x] PRD.md - 产品需求文档
- [x] ARCH.md - 架构设计文档
- [x] DATA_MODEL.md - 数据模型文档
- [x] CHANGELOG.md - 变更日志
- [x] VERSION - 版本号 (0.1.0.0)

### 4. 构建状态
- [x] `cargo build` 编译通过
- [x] `cargo test` 测试通过

---

## 开发计划

### 阶段 1: 核心连接功能 (P0)

| 优先级 | 功能 | 文件 | 说明 |
|--------|------|------|------|
| P0 | MongoDB 真正连接 | `client.rs` | 实现 `MongoConnection::connect()` |
| P0 | 列出数据库 | `client.rs` | 实现 `list_databases()` |
| P0 | 列出集合 | `client.rs` | 实现 `list_collections()` |
| P0 | 连接管理 | `connection/config.rs` | 完善连接配置解析 |

### 阶段 2: TUI 界面框架 (P1)

| 优先级 | 功能 | 文件 | 说明 |
|--------|------|------|------|
| P1 | TUI 主框架 | `main.rs` | 使用 ratatui 构建界面 |
| P1 | 左侧导航栏 | TBD | 数据库/集合树形结构 |
| P1 | 右侧内容区 | TBD | 查询结果展示 |
| P1 | 底部状态栏 | TBD | 连接状态、查询信息 |

### 阶段 3: 查询执行 (P1)

| 优先级 | 功能 | 文件 | 说明 |
|--------|------|------|------|
| P1 | MQL 解析 | `query/executor.rs` | 解析用户输入的查询 |
| P1 | 查询执行 | `query/executor.rs` | 执行 find/aggregate |
| P1 | 语法高亮 | `query/highlighter.rs` | MongoDB 语法高亮 |
| P1 | 自动补全 | `query/autocomplete.rs` | 关键字/集合名补全 |

### 阶段 4: 增强功能 (P2)

| 优先级 | 功能 | 文件 | 说明 |
|--------|------|------|------|
| P2 | 查询模板 | `config/template.rs` | 保存常用查询 |
| P2 | 历史记录 | `config/history.rs` | 查询历史 |
| P2 | 结果格式化 | `result/formatter.rs` | JSON/Table/Tree 视图 |

### 阶段 5: 高级功能 (P3)

| 优先级 | 功能 | 说明 |
|--------|------|------|
| P3 | 用户认证 | 支持 MongoDB Auth |
| P3 | SSL/TLS | 支持加密连接 |
| P3 | 导出功能 | 导出查询结果为 JSON/CSV |

---

## 下一步行动

### 立即执行

```bash
# 1. 启动开发服务器测试编译
cargo run

# 2. 实现 MongoDB 真实连接
# 编辑 mongot-core/src/client.rs 中的 connect() 方法
```

### 推荐开发顺序

1. **先实现连接** - 确保能真正连接 MongoDB
2. **完善 list_databases/list_collections** - 验证基本功能
3. **搭建 TUI 框架** - 建立用户界面
4. **实现查询执行** - 核心功能
5. **添加语法高亮和补全** - 提升体验

---

## 技术栈

- **Runtime**: tokio (单线程)
- **MongoDB**: mongodb crate v3
- **TUI**: ratatui v0.28
- **日志**: tracing + tracing-subscriber
- **配置**: toml
- **存储**: keyring (密钥链)

---

## 相关文档

- [PRD.md](./PRD.md) - 产品需求
- [ARCH.md](./ARCH.md) - 架构设计
- [DATA_MODEL.md](./DATA_MODEL.md) - 数据模型
- [CHANGELOG.md](./CHANGELOG.md) - 变更日志