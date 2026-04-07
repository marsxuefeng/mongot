//! mongot 应用状态管理

use mongot_core::{
    config::TomlConfigStore,
    connection::{ConnectionConfig, ConnectionId, ConnectionManager, ConnectionStatus},
    explorer::{DbTree, TreeNodeId},
    query::{QueryOptions, QueryResult},
};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

/// 应用全局状态
pub struct AppState {
    /// 连接管理
    pub connection: Arc<ConnectionState>,

    /// 导航状态
    pub navigation: Arc<NavigationState>,

    /// 编辑器状态
    pub editor: Arc<EditorState>,

    /// 查询结果状态
    pub result: Arc<ResultState>,

    /// UI 状态
    pub ui: Arc<UIState>,

    /// 配置存储
    pub config_store: Arc<TomlConfigStore>,
}

/// 连接状态
pub struct ConnectionState {
    /// 所有已配置的连接
    pub connections: RwLock<Vec<ConnectionConfig>>,

    /// 连接管理器
    pub manager: RwLock<Option<Arc<ConnectionManager>>>,

    /// 当前活动的连接 ID
    pub active: RwLock<Option<ConnectionId>>,

    /// 连接状态
    pub status: RwLock<ConnectionStatus>,

    /// 连接错误信息
    pub error: RwLock<Option<String>>,
}

impl ConnectionState {
    pub fn new() -> Self {
        Self {
            connections: RwLock::new(Vec::new()),
            manager: RwLock::new(None),
            active: RwLock::new(None),
            status: RwLock::new(ConnectionStatus::Disconnected),
            error: RwLock::new(None),
        }
    }
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self::new()
    }
}

/// 导航状态
pub struct NavigationState {
    /// 树形数据结构
    pub tree: RwLock<DbTree>,

    /// 当前选中的节点路径
    pub selected_path: RwLock<Vec<String>>,

    /// 展开的节点
    pub expanded_nodes: RwLock<Vec<TreeNodeId>>,
}

impl NavigationState {
    pub fn new() -> Self {
        Self {
            tree: RwLock::new(DbTree::new()),
            selected_path: RwLock::new(Vec::new()),
            expanded_nodes: RwLock::new(Vec::new()),
        }
    }
}

impl Default for NavigationState {
    fn default() -> Self {
        Self::new()
    }
}

/// 编辑器状态
#[derive(Clone)]
pub struct EditorState {
    /// 当前查询内容
    pub content: RwLock<String>,

    /// 光标位置
    pub cursor: RwLock<CursorPosition>,

    /// 撤销历史
    pub undo_stack: RwLock<Vec<String>>,

    /// 重做历史
    pub redo_stack: RwLock<Vec<String>>,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            content: RwLock::new(String::new()),
            cursor: RwLock::new(CursorPosition::default()),
            undo_stack: RwLock::new(Vec::new()),
            redo_stack: RwLock::new(Vec::new()),
        }
    }

    pub fn get_content(&self) -> String {
        self.content.read().unwrap().clone()
    }

    pub fn set_content(&self, content: String) {
        *self.content.write().unwrap() = content;
    }

    pub fn push_undo(&self, content: String) {
        let mut stack = self.undo_stack.write().unwrap();
        stack.push(content);
        // 限制撤销历史大小
        if stack.len() > 100 {
            stack.remove(0);
        }
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

/// 光标位置
#[derive(Debug, Clone, Default)]
pub struct CursorPosition {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

/// 结果状态
pub struct ResultState {
    /// 查询结果
    pub documents: RwLock<Vec<String>>,  // JSON 字符串

    /// 分页信息
    pub pagination: RwLock<Pagination>,

    /// 视图模式
    pub view_mode: RwLock<ViewMode>,

    /// 错误信息
    pub error: RwLock<Option<String>>,

    /// 执行统计
    pub stats: RwLock<QueryStats>,
}

impl ResultState {
    pub fn new() -> Self {
        Self {
            documents: RwLock::new(Vec::new()),
            pagination: RwLock::new(Pagination::default()),
            view_mode: RwLock::new(ViewMode::Table),
            error: RwLock::new(None),
            stats: RwLock::new(QueryStats::default()),
        }
    }
}

impl Default for ResultState {
    fn default() -> Self {
        Self::new()
    }
}

/// 分页信息
#[derive(Debug, Clone, Default)]
pub struct Pagination {
    pub current_page: usize,
    pub page_size: usize,
    pub total: usize,
}

impl Pagination {
    pub fn total_pages(&self) -> usize {
        (self.total + self.page_size - 1) / self.page_size
    }
}

/// 视图模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    #[default]
    Table,
    Json,
    Tree,
}

/// 查询统计
#[derive(Debug, Clone, Default)]
pub struct QueryStats {
    pub execution_time_ms: u64,
    pub documents_scanned: i64,
    pub documents_returned: i64,
}

/// UI 状态
pub struct UIState {
    /// 当前激活的标签页
    pub active_tab: RwLock<Tab>,

    /// 焦点区域
    pub focus: RwLock<FocusArea>,

    /// 模态对话框
    pub modal: RwLock<Option<Modal>>,

    /// 帮助面板是否显示
    pub show_help: RwLock<bool>,

    /// 命令面板是否显示
    pub show_command_palette: RwLock<bool>,
}

impl UIState {
    pub fn new() -> Self {
        Self {
            active_tab: RwLock::new(Tab::Query),
            focus: RwLock::new(FocusArea::Editor),
            modal: RwLock::new(None),
            show_help: RwLock::new(false),
            show_command_palette: RwLock::new(false),
        }
    }

    pub fn toggle_help(&self) {
        let mut show = self.show_help.write().unwrap();
        *show = !*show;
    }

    pub fn set_modal(&self, modal: Option<Modal>) {
        *self.modal.write().unwrap() = modal;
    }
}

impl Default for UIState {
    fn default() -> Self {
        Self::new()
    }
}

/// 标签页
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Query,
    Schema,
    Indexes,
    Aggregation,
}

/// 焦点区域
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusArea {
    Sidebar,
    Editor,
    Result,
    Status,
}

/// 模态对话框
#[derive(Debug, Clone)]
pub enum Modal {
    Connection(ConnectionDialog),
    Confirm(ConfirmDialog),
}

/// 连接对话框
#[derive(Debug, Clone)]
pub struct ConnectionDialog {
    pub editing_id: Option<ConnectionId>,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub auth_database: String,
    pub use_tls: bool,
}

impl Default for ConnectionDialog {
    fn default() -> Self {
        Self {
            editing_id: None,
            name: String::new(),
            host: "localhost".to_string(),
            port: 27017,
            username: String::new(),
            password: String::new(),
            auth_database: "admin".to_string(),
            use_tls: false,
        }
    }
}

/// 确认对话框
#[derive(Debug, Clone)]
pub struct ConfirmDialog {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub cancel_label: String,
}

impl AppState {
    pub fn new(config_dir: PathBuf) -> Self {
        let config_store = Arc::new(TomlConfigStore::new(config_dir));

        Self {
            connection: Arc::new(ConnectionState::new()),
            navigation: Arc::new(NavigationState::new()),
            editor: Arc::new(EditorState::new()),
            result: Arc::new(ResultState::new()),
            ui: Arc::new(UIState::new()),
            config_store,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(PathBuf::from("."))
    }
}