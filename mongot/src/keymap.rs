//! 键盘映射定义

use std::collections::HashMap;

/// 键盘快捷键定义
#[derive(Debug, Clone)]
pub struct KeyMap {
    /// 快捷键到命令的映射
    bindings: HashMap<KeyBinding, Command>,
    /// 描述信息
    descriptions: HashMap<Command, String>,
}

impl KeyMap {
    pub fn default_keymap() -> Self {
        let mut bindings = HashMap::new();
        let mut descriptions = HashMap::new();

        // 连接相关
        bindings.insert(KeyBinding::new_ctrl('n'), Command::NewConnection);
        descriptions.insert(Command::NewConnection, "New connection");

        bindings.insert(KeyBinding::new_ctrl('d'), Command::Disconnect);
        descriptions.insert(Command::Disconnect, "Disconnect");

        bindings.insert(KeyBinding::new_ctrl('r'), Command::Refresh);
        descriptions.insert(Command::Refresh, "Refresh");

        // 查询执行
        bindings.insert(KeyBinding::new_ctrl('e'), Command::ExecuteQuery);
        descriptions.insert(Command::ExecuteQuery, "Execute query (Ctrl+Enter)");

        bindings.insert(KeyBinding::new_ctrl('\n'), Command::ExecuteQuery);
        descriptions.insert(Command::ExecuteQuery, "Execute query");

        // 导航
        bindings.insert(KeyBinding::new_ctrl('b'), Command::ToggleSidebar);
        descriptions.insert(Command::ToggleSidebar, "Toggle sidebar");

        bindings.insert(KeyBinding::new_char('\t'), Command::NextFocus);
        descriptions.insert(Command::NextFocus, "Next focus area");

        bindings.insert(KeyBinding::new_ctrl('i'), Command::PrevFocus);
        descriptions.insert(Command::PrevFocus, "Previous focus area");

        // 视图切换
        bindings.insert(KeyBinding::new_alt('1'), Command::ViewTable);
        descriptions.insert(Command::ViewTable, "Table view");

        bindings.insert(KeyBinding::new_alt('2'), Command::ViewJson);
        descriptions.insert(Command::ViewJson, "JSON view");

        bindings.insert(KeyBinding::new_alt('3'), Command::ViewTree);
        descriptions.insert(Command::ViewTree, "Tree view");

        // 编辑器
        bindings.insert(KeyBinding::new_ctrl('z'), Command::Undo);
        descriptions.insert(Command::Undo, "Undo");

        bindings.insert(KeyBinding::new_ctrl('y'), Command::Redo);
        descriptions.insert(Command::Redo, "Redo");

        bindings.insert(KeyBinding::new_ctrl('k'), Command::ClearEditor);
        descriptions.insert(Command::ClearEditor, "Clear editor");

        // 历史和模板
        bindings.insert(KeyBinding::new_ctrl('h'), Command::ShowHistory);
        descriptions.insert(Command::ShowHistory, "Query history");

        bindings.insert(KeyBinding::new_alt('t'), Command::ShowTemplates);
        descriptions.insert(Command::ShowTemplates, "Query templates");

        // 帮助和命令面板
        bindings.insert(KeyBinding::new_char('?'), Command::ShowHelp);
        descriptions.insert(Command::ShowHelp, "Show help");

        bindings.insert(KeyBinding::new_ctrl('p'), Command::ShowCommandPalette);
        descriptions.insert(Command::ShowCommandPalette, "Command palette");

        // 分页
        bindings.insert(KeyBinding::new_char('j'), Command::NextPage);
        descriptions.insert(Command::NextPage, "Next page");

        bindings.insert(KeyBinding::new_char('k'), Command::PrevPage);
        descriptions.insert(Command::PrevPage, "Previous page");

        // 退出
        bindings.insert(KeyBinding::new_ctrl('c'), Command::Quit);
        descriptions.insert(Command::Quit, "Quit");

        Self { bindings, descriptions }
    }

    pub fn get_command(&self, key: &KeyBinding) -> Option<Command> {
        self.bindings.get(key).copied()
    }

    pub fn get_description(&self, command: Command) -> Option<&String> {
        self.descriptions.get(&command)
    }

    pub fn all_bindings(&self) -> Vec<(KeyBinding, Command)> {
        self.bindings.iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }
}

/// 键绑定
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: Option<char>,
    pub code: Option<KeyCode>,
}

impl KeyBinding {
    pub fn new_ctrl(c: char) -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: false,
            key: Some(c.to_ascii_lowercase()),
            code: None,
        }
    }

    pub fn new_alt(c: char) -> Self {
        Self {
            ctrl: false,
            alt: true,
            shift: false,
            key: Some(c.to_ascii_lowercase()),
            code: None,
        }
    }

    pub fn new_char(c: char) -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: c.is_uppercase(),
            key: Some(c.to_ascii_lowercase()),
            code: None,
        }
    }

    pub fn new_code(code: KeyCode) -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            key: None,
            code: Some(code),
        }
    }
}

/// 虚拟键代码
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
    Enter,
    Escape,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

/// 命令
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    // 连接
    NewConnection,
    Connect,
    Disconnect,
    EditConnection,
    DeleteConnection,
    Refresh,

    // 查询
    ExecuteQuery,
    ExplainQuery,
    CancelQuery,

    // 导航
    ToggleSidebar,
    NextFocus,
    PrevFocus,
    NavigateUp,
    NavigateDown,
    ExpandNode,
    CollapseNode,

    // 视图
    ViewTable,
    ViewJson,
    ViewTree,

    // 编辑器
    Undo,
    Redo,
    ClearEditor,
    FormatQuery,

    // 历史和模板
    ShowHistory,
    ShowTemplates,
    SaveAsTemplate,

    // 帮助
    ShowHelp,
    ShowCommandPalette,

    // 分页
    NextPage,
    PrevPage,
    FirstPage,
    LastPage,

    // 退出
    Quit,
    SaveAndQuit,
}