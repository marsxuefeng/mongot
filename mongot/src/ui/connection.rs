//! 连接对话框 UI 组件

use mongot_core::connection::{ConnectionConfig, ConnectionId, ConnectionMeta, ConnectionType};
use ratatui::{
    backend::Backend,
    frame::Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Styled},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    widgets::{InputMode, Password, TextArea},
    Terminal,
};
use std::sync::{Arc, RwLock};

/// 连接对话框模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionDialogMode {
    /// 新建连接
    New,
    /// 编辑连接
    Edit,
    /// 测试连接
    Test,
}

/// 对话框字段
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionField {
    Name,
    Host,
    Port,
    AuthDatabase,
    Username,
    Password,
    ConnectionType,
    Test,
    Save,
    Cancel,
}

impl ConnectionField {
    pub fn next(&self) -> Self {
        match self {
            ConnectionField::Name => ConnectionField::Host,
            ConnectionField::Host => ConnectionField::Port,
            ConnectionField::Port => ConnectionField::AuthDatabase,
            ConnectionField::AuthDatabase => ConnectionField::Username,
            ConnectionField::Username => ConnectionField::Password,
            ConnectionField::Password => ConnectionField::ConnectionType,
            ConnectionField::ConnectionType => ConnectionField::Test,
            ConnectionField::Test => ConnectionField::Save,
            ConnectionField::Save => ConnectionField::Cancel,
            ConnectionField::Cancel => ConnectionField::Name,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            ConnectionField::Name => ConnectionField::Cancel,
            ConnectionField::Host => ConnectionField::Name,
            ConnectionField::Port => ConnectionField::Host,
            ConnectionField::AuthDatabase => ConnectionField::Port,
            ConnectionField::Username => ConnectionField::AuthDatabase,
            ConnectionField::Password => ConnectionField::Username,
            ConnectionField::ConnectionType => ConnectionField::Password,
            ConnectionField::Test => ConnectionField::ConnectionType,
            ConnectionField::Save => ConnectionField::Test,
            ConnectionField::Cancel => ConnectionField::Save,
        }
    }
}

/// 连接对话框状态
pub struct ConnectionDialogState {
    /// 对话框模式
    pub mode: ConnectionDialogMode,

    /// 当前活动的字段
    pub active_field: ConnectionField,

    /// 编辑的连接 ID (编辑模式下使用)
    pub editing_id: Option<ConnectionId>,

    /// 连接名称
    pub name: String,

    /// 主机地址
    pub host: String,

    /// 端口
    pub port: String,

    /// 认证数据库
    pub auth_database: String,

    /// 用户名
    pub username: String,

    /// 密码
    pub password: String,

    /// 连接类型
    pub conn_type: ConnectionType,

    /// 测试结果消息
    pub test_message: Option<String>,

    /// 测试是否成功
    pub test_success: bool,

    /// 是否可见
    pub visible: bool,
}

impl ConnectionDialogState {
    pub fn new() -> Self {
        Self {
            mode: ConnectionDialogMode::New,
            active_field: ConnectionField::Name,
            editing_id: None,
            name: String::new(),
            host: String::from("localhost"),
            port: String::from("27017"),
            auth_database: String::new(),
            username: String::new(),
            password: String::new(),
            conn_type: ConnectionType::Standard,
            test_message: None,
            test_success: false,
            visible: false,
        }
    }

    /// 从连接元数据加载
    pub fn from_meta(meta: &ConnectionMeta) -> Self {
        Self {
            mode: ConnectionDialogMode::Edit,
            active_field: ConnectionField::Name,
            editing_id: Some(meta.id.clone()),
            name: meta.name.clone(),
            host: meta.host.clone(),
            port: meta.port.to_string(),
            auth_database: meta.auth_database.clone().unwrap_or_default(),
            username: String::new(),
            password: String::new(),
            conn_type: meta.conn_type,
            test_message: None,
            test_success: false,
            visible: true,
        }
    }

    /// 显示对话框
    pub fn show(&mut self) {
        self.visible = true;
        self.test_message = None;
        self.test_success = false;
    }

    /// 隐藏对话框
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// 切换可见性
    pub fn toggle(&mut self) {
        if self.visible {
            self.hide();
        } else {
            self.show();
        }
    }

    /// 转换为连接配置
    pub fn to_config(&self) -> ConnectionConfig {
        ConnectionConfig::new(
            self.name.clone(),
            self.host.clone(),
            self.port.parse().unwrap_or(27017),
        )
    }

    /// 重置表单
    pub fn reset(&mut self) {
        self.mode = ConnectionDialogMode::New;
        self.active_field = ConnectionField::Name;
        self.editing_id = None;
        self.name.clear();
        self.host = String::from("localhost");
        self.port = String::from("27017");
        self.auth_database.clear();
        self.username.clear();
        self.password.clear();
        self.conn_type = ConnectionType::Standard;
        self.test_message = None;
        self.test_success = false;
    }
}

impl Default for ConnectionDialogState {
    fn default() -> Self {
        Self::new()
    }
}

/// 渲染连接对话框
pub fn render_connection_dialog<B: Backend>(
    f: &mut Frame<B>,
    area: Rect,
    state: &ConnectionDialogState,
) {
    if !state.visible {
        return;
    }

    // 半透明背景
    let popup_area = centered_rect(70, 80, area);
    f.render_widget(Clear, popup_area);

    // 对话框容器
    let block = Block::default()
        .title(match state.mode {
            ConnectionDialogMode::New => " New Connection ",
            ConnectionDialogMode::Edit => " Edit Connection ",
            ConnectionDialogMode::Test => " Test Connection ",
        })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .border_type(ratatui::widgets::BorderType::Rounded);

    f.render_widget(block, popup_area);

    // 内部内容区域
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Name
            Constraint::Length(3), // Host:Port
            Constraint::Length(3), // Auth Database
            Constraint::Length(3), // Username
            Constraint::Length(3), // Password
            Constraint::Length(3), // Connection Type
            Constraint::Length(3), // Test result
            Constraint::Length(3), // Buttons
        ])
        .padding(1)
        .split(popup_area);

    // Name 字段
    render_field(
        f,
        inner[0],
        "Name:",
        &state.name,
        state.active_field == ConnectionField::Name,
    );

    // Host:Port 行
    let host_port_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(70),
            Constraint::Percentage(30),
        ])
        .split(inner[1]);

    render_field(
        f,
        host_port_area[0],
        "Host:",
        &state.host,
        state.active_field == ConnectionField::Host,
    );
    render_field(
        f,
        host_port_area[1],
        "Port:",
        &state.port,
        state.active_field == ConnectionField::Port,
    );

    // Auth Database
    render_field(
        f,
        inner[2],
        "Auth DB:",
        &state.auth_database,
        state.active_field == ConnectionField::AuthDatabase,
    );

    // Username
    render_field(
        f,
        inner[3],
        "Username:",
        &state.username,
        state.active_field == ConnectionField::Username,
    );

    // Password (显示为掩码)
    let password_display = "*".repeat(state.password.len());
    render_field(
        f,
        inner[4],
        "Password:",
        &password_display,
        state.active_field == ConnectionField::Password,
    );

    // Connection Type
    let conn_type_str = match state.conn_type {
        ConnectionType::Standard => "Standard",
        ConnectionType::ReplicaSet => "Replica Set",
        ConnectionType::Atlas => "Atlas",
    };
    render_field(
        f,
        inner[5],
        "Type:",
        conn_type_str,
        state.active_field == ConnectionField::ConnectionType,
    );

    // Test result
    if let Some(ref msg) = state.test_message {
        let color = if state.test_success { Color::Green } else { Color::Red };
        let p = Paragraph::new(msg.as_str())
            .style(Style::default().fg(color))
            .alignment(Alignment::Center);
        f.render_widget(p, inner[6]);
    }

    // Buttons
    let button_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(inner[7]);

    render_button(f, button_area[0], "Test", state.active_field == ConnectionField::Test);
    render_button(f, button_area[1], "Save", state.active_field == ConnectionField::Save);
    render_button(f, button_area[2], "Cancel", state.active_field == ConnectionField::Cancel);
    // Connection types cycle button
    render_button(f, button_area[3], "Type", true);
}

/// 渲染单个字段
fn render_field<B: Backend>(
    f: &mut Frame<B>,
    area: Rect,
    label: &str,
    value: &str,
    active: bool,
) {
    let style = if active {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };

    let label_style = Style::default().fg(Color::DarkGray);

    let content = format!("{} {}", label, value);
    let p = Paragraph::new(content.as_str())
        .style(style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(label_style)
                .border_type(ratatui::widgets::BorderType::Rounded),
        );

    f.render_widget(p, area);
}

/// 渲染按钮
fn render_button<B: Backend>(f: &mut Frame<B>, area: Rect, label: &str, active: bool) {
    let style = if active {
        Style::default().fg(Color::Black).bg(Color::Cyan)
    } else {
        Style::default().fg(Color::White)
    };

    let p = Paragraph::new(label)
        .style(style)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(style)
                .border_type(ratatui::widgets::BorderType::Rounded),
        );

    f.render_widget(p, area);
}

/// 计算居中的矩形
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// 处理连接对话框的键盘事件
pub fn handle_connection_dialog_key(
    state: &mut ConnectionDialogState,
    key: ratatui::event::KeyCode,
    ctrl: bool,
) -> ConnectionDialogAction {
    match key {
        ratatui::event::KeyCode::Tab => {
            state.active_field = state.active_field.next();
            ConnectionDialogAction::None
        }
        ratatui::event::KeyCode::BackTab => {
            state.active_field = state.active_field.prev();
            ConnectionDialogAction::None
        }
        ratatui::event::KeyCode::Up | ratatui::event::KeyCode::Char('k') => {
            if ctrl {
                state.active_field = state.active_field.prev();
            }
            ConnectionDialogAction::None
        }
        ratatui::event::KeyCode::Down | ratatui::event::KeyCode::Char('j') => {
            if ctrl {
                state.active_field = state.active_field.next();
            }
            ConnectionDialogAction::None
        }
        ratatui::event::KeyCode::Enter => {
            match state.active_field {
                ConnectionField::Test => ConnectionDialogAction::Test,
                ConnectionField::Save => ConnectionDialogAction::Save,
                ConnectionField::Cancel => ConnectionDialogAction::Cancel,
                ConnectionField::ConnectionType => {
                    state.conn_type = match state.conn_type {
                        ConnectionType::Standard => ConnectionType::ReplicaSet,
                        ConnectionType::ReplicaSet => ConnectionType::Atlas,
                        ConnectionType::Atlas => ConnectionType::Standard,
                    };
                    ConnectionDialogAction::None
                }
                _ => ConnectionDialogAction::None,
            }
        }
        ratatui::event::KeyCode::Esc => ConnectionDialogAction::Cancel,
        ratatui::event::KeyCode::Char(c) => {
            match state.active_field {
                ConnectionField::Name => state.name.push(c),
                ConnectionField::Host => state.host.push(c),
                ConnectionField::Port => {
                    if c.is_numeric() {
                        state.port.push(c);
                    }
                }
                ConnectionField::AuthDatabase => state.auth_database.push(c),
                ConnectionField::Username => state.username.push(c),
                ConnectionField::Password => state.password.push(c),
                _ => {}
            }
            ConnectionDialogAction::None
        }
        ratatui::event::KeyCode::Backspace => {
            match state.active_field {
                ConnectionField::Name => { state.name.pop(); }
                ConnectionField::Host => { state.host.pop(); }
                ConnectionField::Port => { state.port.pop(); }
                ConnectionField::AuthDatabase => { state.auth_database.pop(); }
                ConnectionField::Username => { state.username.pop(); }
                ConnectionField::Password => { state.password.pop(); }
                _ => {}
            }
            ConnectionDialogAction::None
        }
        _ => ConnectionDialogAction::None,
    }
}

/// 连接对话框动作
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionDialogAction {
    None,
    Test,
    Save,
    Cancel,
}