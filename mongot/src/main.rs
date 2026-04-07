//! mongot - MongoDB TUI 客户端入口
//!
//! 使用已有的 UI 组件实现完整的 TUI 功能

mod theme;

use mongot_core::{
    config::TomlConfigStore,
    query::highlighter::SyntaxHighlighter,
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Paragraph, List, ListItem, Row, Table, Clear},
    widgets::block::Title,
    text::{Line, Span},
    Frame, Terminal,
};
use std::io;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use chrono::Local;
use tracing_subscriber::{fmt, EnvFilter};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

use theme::{Theme, ThemeMode};

/// 调试日志写到文件
fn debug_log(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/mongot_debug.log")
    {
        let _ = writeln!(file, "[{}] {}", Local::now().format("%H:%M:%S%.3f"), msg);
    }
    eprintln!("{}", msg);
}

/// 连接对话框状态
struct ConnectionDialog {
    visible: bool,
    active_field: usize,
    name: String,
    host: String,
    port: String,
    username: String,
    password: String,
}

impl ConnectionDialog {
    fn new() -> Self {
        Self {
            visible: false,
            active_field: 0,
            name: String::new(),
            host: String::from("localhost"),
            port: String::from("27017"),
            username: String::new(),
            password: String::new(),
        }
    }

    fn toggle(&mut self) {
        self.visible = !self.visible;
    }
}

const CONN_FIELDS: [&str; 6] = ["Name", "Host", "Port", "Username", "Password", "Save"];

/// 应用状态
/// 连接状态
#[derive(Debug, Clone, PartialEq, Eq)]
enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

/// 连接项
#[derive(Debug, Clone)]
struct ConnectionItem {
    name: String,
    host: String,
    port: String,
    state: ConnectionState,
    database: Option<String>,
}

impl ConnectionItem {
    fn new(name: &str, host: &str, port: &str) -> Self {
        Self {
            name: name.to_string(),
            host: host.to_string(),
            port: port.to_string(),
            state: ConnectionState::Disconnected,
            database: None,
        }
    }

    fn display_text(&self, theme: &Theme) -> String {
        let icon = match &self.state {
            ConnectionState::Disconnected => "○",
            ConnectionState::Connecting => "◐",
            ConnectionState::Connected => "●",
            ConnectionState::Error(_) => "✕",
        };

        let state_color = match &self.state {
            ConnectionState::Disconnected => theme.fg_muted,
            ConnectionState::Connecting => theme.warning,
            ConnectionState::Connected => theme.success,
            ConnectionState::Error(_) => theme.error,
        };

        let status = match &self.state {
            ConnectionState::Disconnected => format!("{}:{}", self.host, self.port),
            ConnectionState::Connecting => "connecting...".to_string(),
            ConnectionState::Connected => {
                if let Some(ref db) = self.database {
                    format!("{} ✓", db)
                } else {
                    "connected".to_string()
                }
            }
            ConnectionState::Error(e) => e.clone(),
        };

        format!("{} {} • {}", icon, self.name, status)
    }
}

/// 应用状态
struct App {
    // Query state
    query: RwLock<String>,
    cursor_position: RwLock<usize>,

    // Result state
    documents: RwLock<Vec<String>>,
    view_mode: RwLock<ResultViewMode>,
    current_page: RwLock<usize>,
    page_size: usize,
    total: RwLock<usize>,
    execution_time_ms: RwLock<u64>,
    error: RwLock<Option<String>>,

    // Connection state
    connected: RwLock<bool>,
    current_db: RwLock<Option<String>>,
    current_collection: RwLock<Option<String>>,

    // UI state
    show_help: RwLock<bool>,
    sidebar_width: u16,
    theme: Theme,
    connections: RwLock<Vec<ConnectionItem>>,
    selected_connection: RwLock<Option<usize>>,

    // Connection dialog state
    connection_dialog: RwLock<ConnectionDialog>,
}

/// 结果视图模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ResultViewMode {
    #[default]
    Table,
    Json,
    Tree,
}

impl App {
    fn new() -> Self {
        Self {
            query: RwLock::new(String::new()),
            cursor_position: RwLock::new(0),
            documents: RwLock::new(vec![
                String::from("Welcome to mongot!\n\nPress Ctrl+E or Ctrl+Enter to execute query.\nPress 'n' or 'c' (when query empty) to create new connection.\nPress ? for help.\n\nHint: Type a query like:\n  db.users.find({})")
            ]),
            view_mode: RwLock::new(ResultViewMode::Table),
            current_page: RwLock::new(0),
            page_size: 20,
            total: RwLock::new(1),
            execution_time_ms: RwLock::new(0),
            error: RwLock::new(None),
            connected: RwLock::new(false),
            current_db: RwLock::new(None),
            current_collection: RwLock::new(None),
            show_help: RwLock::new(false),
            sidebar_width: 25,
            theme: Theme::detect(), // 检测系统主题
            connections: RwLock::new(vec![]),
            selected_connection: RwLock::new(None),
            connection_dialog: RwLock::new(ConnectionDialog::new()),
        }
    }

    fn toggle_connection_dialog(&self) {
        let mut dialog = self.connection_dialog.write().unwrap();
        dialog.toggle();
        debug_log(&format!("TOGGLE dialog: visible now = {}", dialog.visible));
    }

    fn is_connection_dialog_visible(&self) -> bool {
        self.connection_dialog.read().unwrap().visible
    }

    fn push_char(&self, c: char) {
        let mut query = self.query.write().unwrap();
        let mut pos = self.cursor_position.write().unwrap();
        let query_str: &mut String = &mut query;
        let idx = (*pos).min(query_str.len());
        query_str.insert(idx, c);
        *pos = idx + 1;
    }

    fn backspace(&self) {
        let mut query = self.query.write().unwrap();
        let mut pos = self.cursor_position.write().unwrap();
        if *pos > 0 && !query.is_empty() {
            let idx = (*pos - 1).min(query.len());
            query.remove(idx);
            *pos = idx;
        }
    }

    fn move_cursor_left(&self) {
        let mut pos = self.cursor_position.write().unwrap();
        *pos = pos.saturating_sub(1);
    }

    fn move_cursor_right(&self) {
        let query = self.query.read().unwrap();
        let mut pos = self.cursor_position.write().unwrap();
        *pos = (*pos + 1).min(query.len());
    }

    fn move_cursor_to_start(&self) {
        *self.cursor_position.write().unwrap() = 0;
    }

    fn move_cursor_to_end(&self) {
        let query = self.query.read().unwrap();
        *self.cursor_position.write().unwrap() = query.len();
    }

    fn clear_query(&self) {
        *self.query.write().unwrap() = String::new();
        *self.cursor_position.write().unwrap() = 0;
    }

    fn toggle_help(&self) {
        let mut show = self.show_help.write().unwrap();
        *show = !*show;
    }

    fn toggle_view_mode(&self) {
        let mut mode = self.view_mode.write().unwrap();
        *mode = match *mode {
            ResultViewMode::Table => ResultViewMode::Json,
            ResultViewMode::Json => ResultViewMode::Tree,
            ResultViewMode::Tree => ResultViewMode::Table,
        };
    }

    fn get_query(&self) -> String {
        self.query.read().unwrap().clone()
    }

    fn get_theme(&self) -> &Theme {
        &self.theme
    }

    fn get_cursor_position(&self) -> usize {
        *self.cursor_position.read().unwrap()
    }

    fn current_line(&self) -> usize {
        let query = self.query.read().unwrap();
        let pos = *self.cursor_position.read().unwrap();
        // 安全处理：确保pos在字符边界上
        let safe_pos = pos.min(query.len());
        if safe_pos < query.len() && !query.is_char_boundary(safe_pos) {
            query[..safe_pos].matches('\n').count()
        } else {
            query[..safe_pos].matches('\n').count()
        }
    }

    fn current_column(&self) -> usize {
        let query = self.query.read().unwrap();
        let pos = *self.cursor_position.read().unwrap();
        // 安全处理：确保pos在字符边界上
        let safe_pos = pos.min(query.len());
        let line_start = if safe_pos < query.len() && !query.is_char_boundary(safe_pos) {
            // 找到前一个字符边界
            let byte_pos = safe_pos.saturating_sub(1);
            query[..byte_pos].rsplit_once('\n').map(|(s, _)| s.len() + 1).unwrap_or(0)
        } else {
            query[..safe_pos].rfind('\n').map(|p| p + 1).unwrap_or(0)
        };
        safe_pos - line_start
    }
}

fn main() -> io::Result<()> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    tracing::info!("Starting mongot {}", env!("CARGO_PKG_VERSION"));

    // 初始化配置目录
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mongot");

    if let Err(e) = std::fs::create_dir_all(&config_dir) {
        tracing::error!("Failed to create config directory: {}", e);
    }

    // 加载配置
    let store = TomlConfigStore::new(config_dir.clone());
    let config = store.load().unwrap_or_default();
    tracing::info!("Loaded config with {} templates", config.templates.len());

    // 创建应用状态
    let app = Arc::new(App::new());

    // 创建终端
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    // 启动 TUI 事件循环
    run_tui(&mut terminal, app)?;

    Ok(())
}

fn run_tui(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: Arc<App>) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            let area = f.area();

            // 主布局：状态栏 + 内容区
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),   // 状态栏
                    Constraint::Min(0),      // 内容区
                ])
                .split(area);

            // 渲染状态栏
            render_status(f, chunks[0], &app);

            // 内容区：侧边栏 + 主编辑区
            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(app.sidebar_width),
                    Constraint::Min(0),
                ])
                .split(chunks[1]);

            // 渲染侧边栏
            render_sidebar(f, main_chunks[0], &app);

            // 主编辑区：编辑器 + 结果区
            let content_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(40),  // 编辑器占 40%
                    Constraint::Min(0),          // 结果区自适应
                ])
                .split(main_chunks[1]);

            // 渲染编辑器（带语法高亮）
            render_editor(f, content_chunks[0], &app);

            // 渲染结果（支持 Table/JSON/Tree 视图）
            render_result(f, content_chunks[1], &app);

            // 渲染帮助面板（覆盖层）
            if *app.show_help.read().unwrap() {
                render_help_panel(f, area, &app.theme);
            }

            // 渲染连接对话框
            if app.is_connection_dialog_visible() {
                let dialog_state = app.connection_dialog.read().unwrap();
                render_connection_dialog(f, area, &dialog_state, &app.theme);
            }
        })?;

        // 处理输入事件
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // 如果显示帮助，按 Esc 或 ? 或 q 关闭
                if *app.show_help.read().unwrap() {
                    if matches!(key.code, KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q')) {
                        *app.show_help.write().unwrap() = false;
                    }
                    continue;
                }

                // 如果显示连接对话框，按 Esc 关闭
                let dialog_visible = app.is_connection_dialog_visible();
                debug_log(&format!("EVENT: key={:?}, dialog_visible={}", key.code, dialog_visible));
                if dialog_visible {
                    debug_log("  -> Handling in dialog mode");
                    if key.code == KeyCode::Esc {
                        app.toggle_connection_dialog();
                    }
                    // Tab 切换字段
                    if key.code == KeyCode::Tab {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        dialog.active_field = (dialog.active_field + 1) % CONN_FIELDS.len();
                    }
                    // Shift+Tab 后退字段
                    if key.code == KeyCode::BackTab {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        dialog.active_field = if dialog.active_field == 0 {
                            CONN_FIELDS.len() - 1
                        } else {
                            dialog.active_field - 1
                        };
                    }
                    // 方向键上下切换字段
                    if key.code == KeyCode::Down || key.code == KeyCode::Right {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        dialog.active_field = (dialog.active_field + 1) % CONN_FIELDS.len();
                    }
                    if key.code == KeyCode::Up || key.code == KeyCode::Left {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        dialog.active_field = if dialog.active_field == 0 {
                            CONN_FIELDS.len() - 1
                        } else {
                            dialog.active_field - 1
                        };
                    }
                    // Enter: 保存连接 (仅在 Save 按钮时关闭对话框)
                    if key.code == KeyCode::Enter {
                        let dialog = app.connection_dialog.read().unwrap();
                        if dialog.active_field == 5 { // Save
                            debug_log("  -> Save pressed, connecting...");
                            let msg = format!("Connecting to {}:{}...", dialog.host, dialog.port);
                            *app.documents.write().unwrap() = vec![msg];
                            *app.connected.write().unwrap() = true;
                            drop(dialog);
                            app.toggle_connection_dialog();
                        } else {
                            debug_log(&format!("  -> Enter on field {}, staying in dialog", dialog.active_field));
                        }
                        continue;
                    }
                    // 字符输入到活动字段
                    if let KeyCode::Char(c) = key.code {
                        debug_log(&format!("  -> CHAR input: '{}', field={}", c, app.connection_dialog.read().unwrap().active_field));
                        let mut dialog = app.connection_dialog.write().unwrap();
                        match dialog.active_field {
                            0 => {
                                dialog.name.push(c);
                                debug_log(&format!("  -> Pushed to name: '{}'", dialog.name));
                            }
                            1 => {
                                dialog.host.push(c);
                                debug_log(&format!("  -> Pushed to host: '{}'", dialog.host));
                            }
                            2 => {
                                dialog.port.push(c);
                                debug_log(&format!("  -> Pushed to port: '{}'", dialog.port));
                            }
                            3 => dialog.username.push(c),
                            4 => dialog.password.push(c),
                            _ => {}
                        }
                    }
                    // Backspace 删除字符
                    if key.code == KeyCode::Backspace {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        match dialog.active_field {
                            0 => { dialog.name.pop(); }
                            1 => { dialog.host.pop(); }
                            2 => { dialog.port.pop(); }
                            3 => { dialog.username.pop(); }
                            4 => { dialog.password.pop(); }
                            _ => {}
                        }
                    }
                    continue;
                }

                match key.code {
                    // Ctrl+C: 退出
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        break;
                    }

                    // n: 仅在查询为空时新建连接
                    KeyCode::Char('n') => {
                        let query = app.get_query();
                        debug_log(&format!("KEY 'n': query_is_empty={}, query='{}'", query.is_empty(), query));
                        if query.is_empty() {
                            debug_log("  -> Opening connection dialog");
                            app.toggle_connection_dialog();
                            debug_log(&format!("  -> Dialog visible: {}", app.is_connection_dialog_visible()));
                        } else {
                            debug_log("  -> Pushing 'n' to query");
                            app.push_char('n');
                        }
                    }

                    // c: 仅在查询为空时新建连接 (备选)
                    KeyCode::Char('c') => {
                        let query = app.get_query();
                        if query.is_empty() {
                            app.toggle_connection_dialog();
                        } else {
                            app.push_char('c');
                        }
                    }

                    // Ctrl+E: 执行查询
                    KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        execute_query(&app);
                    }

                    // Ctrl+Enter: 同样执行查询
                    KeyCode::Enter if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        execute_query(&app);
                    }

                    // ?: 切换帮助
                    KeyCode::Char('?') => {
                        app.toggle_help();
                    }

                    // Tab: 切换结果视图
                    KeyCode::Tab => {
                        app.toggle_view_mode();
                    }

                    // Esc: 清除输入
                    KeyCode::Esc => {
                        app.clear_query();
                    }

                    // Backspace: 删除字符
                    KeyCode::Backspace => {
                        app.backspace();
                    }

                    // 方向键
                    KeyCode::Left => {
                        app.move_cursor_left();
                    }
                    KeyCode::Right => {
                        app.move_cursor_right();
                    }
                    KeyCode::Home => {
                        app.move_cursor_to_start();
                    }
                    KeyCode::End => {
                        app.move_cursor_to_end();
                    }

                    // 字符输入（添加到编辑器）
                    KeyCode::Char(c) => {
                        app.push_char(c);
                    }

                    _ => {}
                }
            }
        }
    }

    Ok(())
}

fn render_status(f: &mut Frame, area: Rect, app: &Arc<App>) {
    let theme = app.get_theme();
    let connected = *app.connected.read().unwrap();
    let db = app.current_db.read().unwrap().clone();
    let coll = app.current_collection.read().unwrap().clone();
    let time = *app.execution_time_ms.read().unwrap();
    let count = *app.total.read().unwrap();

    let status = if connected {
        let mut s = String::from("● Connected");
        if let Some(ref d) = db {
            s.push_str(&format!(" | {}", d));
            if let Some(ref c) = coll {
                s.push('.');
                s.push_str(c);
            }
        }
        if time > 0 {
            s.push_str(&format!(" | {}ms", time));
        }
        if count > 0 {
            s.push_str(&format!(" | {} docs", count));
        }
        s
    } else {
        String::from("○ Disconnected | Type query below | Press ? for help")
    };

    let paragraph = Paragraph::new(status)
        .style(Style::default().fg(theme.fg_primary).bg(theme.bg_secondary))
        .block(Block::default()
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(theme.border_type)
            .border_style(Style::default().fg(theme.border)));

    f.render_widget(paragraph, area);
}

fn render_sidebar(f: &mut Frame, area: Rect, app: &Arc<App>) {
    let theme = app.get_theme();
    let connections = app.connections.read().unwrap();
    let selected = *app.selected_connection.read().unwrap();
    let connected = *app.connected.read().unwrap();
    let current_db = app.current_db.read().unwrap().clone();

    // 构建侧边栏项目
    let mut items: Vec<ListItem> = Vec::new();

    // 显示保存的连接
    for (i, conn) in connections.iter().enumerate() {
        let is_selected = selected == Some(i);
        let display = conn.display_text(theme);

        let style = if is_selected {
            Style::default().fg(theme.highlight_fg).bg(theme.highlight_bg)
        } else {
            match &conn.state {
                ConnectionState::Disconnected => Style::default().fg(theme.fg_muted),
                ConnectionState::Connecting => Style::default().fg(theme.warning),
                ConnectionState::Connected => Style::default().fg(theme.fg_primary),
                ConnectionState::Error(_) => Style::default().fg(theme.error),
            }
        };

        items.push(ListItem::new(Line::from(Span::styled(display, style))));
    }

    // 如果有连接，添加分隔线
    if !connections.is_empty() {
        items.push(ListItem::new(Line::from(Span::raw(""))));
    }

    // 添加新建连接按钮
    let new_conn_style = Style::default()
        .fg(theme.accent)
        .add_modifier(Modifier::BOLD);
    items.push(ListItem::new(Line::from(Span::styled("+ New Connection", new_conn_style))));

    // 显示连接状态摘要
    let status_line = if connected {
        if let Some(ref db) = current_db {
            format!("● Connected to {}", db)
        } else {
            "● Connected".to_string()
        }
    } else {
        "○ No active connection".to_string()
    };

    items.push(ListItem::new(Line::from(Span::raw(""))));
    items.push(ListItem::new(Line::from(Span::styled(
        status_line,
        if connected {
            Style::default().fg(theme.success)
        } else {
            Style::default().fg(theme.fg_muted)
        },
    ))));

    let list = List::new(items)
        .block(Block::default()
            .title("Connections")
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(theme.border_type)
            .border_style(Style::default().fg(theme.border)))
        .style(Style::default().fg(theme.fg_primary))
        .highlight_style(Style::default().fg(theme.highlight_fg).bg(theme.highlight_bg));

    f.render_widget(list, area);
}

/// 使用语法高亮渲染编辑器
fn render_editor(f: &mut Frame, area: Rect, app: &Arc<App>) {
    let theme = app.get_theme();
    let query = app.get_query();

    // 使用语法高亮渲染
    let highlighted_lines: Vec<Line> = query
        .lines()
        .map(|line| {
            let spans = SyntaxHighlighter::highlight(line);
            let chars: Vec<char> = line.chars().collect();

            if spans.is_empty() {
                return Line::from(Span::styled(line, Style::default().fg(theme.fg_primary)));
            }

            let mut result_spans: Vec<Span<'static>> = Vec::new();
            let mut last_end = 0;

            for span in spans {
                if span.start > last_end {
                    let plain_text: String = chars[last_end..span.start].iter().collect();
                    if !plain_text.is_empty() {
                        result_spans.push(Span::styled(plain_text, Style::default().fg(theme.fg_primary)));
                    }
                }

                if span.end <= chars.len() {
                    let highlighted_text: String = chars[span.start..span.end].iter().collect();
                    let color = match span.style {
                        mongot_core::query::highlighter::HighlightStyle::Keyword => theme.syntax_keyword,
                        mongot_core::query::highlighter::HighlightStyle::String => theme.syntax_string,
                        mongot_core::query::highlighter::HighlightStyle::Number => theme.syntax_number,
                        mongot_core::query::highlighter::HighlightStyle::Comment => theme.syntax_comment,
                        mongot_core::query::highlighter::HighlightStyle::Object => theme.syntax_object,
                        _ => theme.fg_primary,
                    };
                    result_spans.push(Span::styled(highlighted_text, Style::default().fg(color)));
                }

                last_end = span.end;
            }

            if last_end < chars.len() {
                let remaining: String = chars[last_end..].iter().collect();
                if !remaining.is_empty() {
                    result_spans.push(Span::styled(remaining, Style::default().fg(theme.fg_primary)));
                }
            }

            Line::from(result_spans)
        })
        .collect();

    // 如果内容为空，显示占位符
    let content = if query.is_empty() {
        vec![Line::from(Span::styled(
            "Enter MongoDB query (e.g., db.users.find({}))",
            Style::default().fg(theme.fg_muted),
        ))]
    } else {
        highlighted_lines
    };

    let paragraph = ratatui::text::Text::from(content);

    let mut block = Block::default()
        .title(Title::from("Query Editor [Ctrl+E: execute, Tab: change view]"))
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(theme.border));

    f.render_widget(&block, area);

    // 渲染编辑器内容
    let inner = block.inner(area);
    f.render_widget(Paragraph::new(paragraph).style(Style::default().bg(theme.bg_primary).fg(theme.fg_primary)), inner);
}

fn render_result(f: &mut Frame, area: Rect, app: &Arc<App>) {
    let theme = app.get_theme();
    let error = app.error.read().unwrap();
    let docs = app.documents.read().unwrap();
    let view_mode = *app.view_mode.read().unwrap();
    let total = *app.total.read().unwrap();
    let current_page = *app.current_page.read().unwrap();
    let page_size = app.page_size;
    let total_pages = (total + page_size - 1) / page_size;

    // 构建标题 - 更丰富的显示
    let view_icons = match view_mode {
        ResultViewMode::Table => "▦ Table",
        ResultViewMode::Json => "{ } JSON",
        ResultViewMode::Tree => "⊢ Tree",
    };

    let title = if total == 0 {
        format!("Results • {} • No data", view_icons)
    } else {
        format!(
            "Results • {} • {}/{} ({} total)",
            view_icons,
            current_page + 1,
            total_pages.max(1),
            total
        )
    };

    // 根据状态显示边框颜色
    let border_color = if error.is_some() {
        theme.error
    } else if !docs.is_empty() {
        theme.border
    } else {
        theme.border
    };

    let block = Block::default()
        .title(title)
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(border_color));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    // 显示错误 - 带图标和样式
    if let Some(ref e) = *error {
        let error_lines = vec![
            Line::from(vec![
                Span::styled("✕ ", Style::default().fg(theme.error).add_modifier(Modifier::BOLD)),
                Span::styled("Error", Style::default().fg(theme.error).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(""),
            Line::from(Span::styled(e, Style::default().fg(theme.fg_primary))),
        ];
        let para = Paragraph::new(error_lines)
            .style(Style::default().fg(theme.error))
            .block(Block::default()
                .borders(ratatui::widgets::Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(theme.error))
        );
        f.render_widget(para, inner);
        return;
    }

    // 显示空结果 - 更友好的界面
    if docs.is_empty() {
        let empty_lines = vec![
            Line::from(vec![
                Span::styled("○ ", Style::default().fg(theme.fg_muted)),
                Span::styled("No results", Style::default().fg(theme.fg_secondary).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(""),
            Line::from(Span::styled("Execute a query to see results here", Style::default().fg(theme.fg_muted))),
        ];
        let para = Paragraph::new(empty_lines)
            .style(Style::default().fg(theme.fg_muted))
            .block(Block::default()
                .borders(ratatui::widgets::Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border))
        );
        f.render_widget(para, inner);
        return;
    }

    // 根据视图模式渲染
    match view_mode {
        ResultViewMode::Table => render_table_view(f, inner, &docs, theme),
        ResultViewMode::Json => render_json_view(f, inner, &docs, theme),
        ResultViewMode::Tree => render_tree_view(f, inner, &docs, theme),
    }
}

fn render_table_view(f: &mut Frame, area: Rect, docs: &[String], theme: &Theme) {
    let rows: Vec<Row> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| {
            let display = if doc.len() > area.width as usize - 10 {
                format!("{}...", &doc[..(area.width as usize - 13)])
            } else {
                doc.clone()
            };
            // 交替行颜色
            let row_style = if i % 2 == 0 {
                Style::default().fg(theme.fg_primary)
            } else {
                Style::default().fg(theme.fg_secondary)
            };
            Row::new(vec![format!("{}", i + 1), display])
                .style(row_style)
        })
        .collect();

    if rows.is_empty() {
        return;
    }

    let table = Table::new(rows, [Constraint::Length(5), Constraint::Min(10)])
        .block(Block::default()
            .style(Style::default().bg(theme.bg_tertiary)))
        .style(Style::default().fg(theme.fg_primary));

    f.render_widget(table, area);
}

fn render_json_view(f: &mut Frame, area: Rect, docs: &[String], theme: &Theme) {
    let mut lines = Vec::new();

    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            lines.push(Line::from(""));
        }

        // 文档编号
        let doc_num = format!("{}. ", i + 1);
        lines.push(Line::from(vec![
            Span::styled(doc_num, Style::default().fg(theme.fg_muted)),
        ]));

        // 对JSON进行简单的语法高亮
        let highlighted = highlight_json(doc, theme);
        lines.extend(highlighted);
    }

    let text = ratatui::text::Text::from(lines);
    let paragraph = Paragraph::new(text).scroll((0, 0));

    f.render_widget(paragraph, area);
}

/// 简单的JSON语法高亮
#[allow(dead_code)]
fn highlight_json(json: &str, theme: &Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    for line in json.lines() {
        let mut spans: Vec<Span> = Vec::new();
        let mut chars: Vec<char> = line.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let c = chars[i];

            // 字符串
            if c == '"' {
                let mut end = i + 1;
                while end < chars.len() && chars[end] != '"' {
                    if chars[end] == '\\' {
                        end += 1; // 跳过转义字符
                    }
                    end += 1;
                }
                if end < chars.len() {
                    end += 1; // 包含结束引号
                }

                let string_content: String = chars[i..end].iter().collect();

                // 检查是否是键（后面跟着冒号）
                let is_key = end < chars.len() && chars[end] == ':';
                let color = if is_key {
                    theme.syntax_keyword
                } else {
                    theme.syntax_string
                };

                spans.push(Span::styled(string_content, Style::default().fg(color)));
                i = end;
            }
            // 数字
            else if c.is_ascii_digit() || c == '-' {
                let mut end = i;
                while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.' || chars[end] == '-' || chars[end] == 'e' || chars[end] == 'E' || chars[end] == '+') {
                    end += 1;
                }
                let num: String = chars[i..end].iter().collect();
                spans.push(Span::styled(num, Style::default().fg(theme.syntax_number)));
                i = end;
            }
            // 布尔值和null
            else if line[i..].starts_with("true") {
                spans.push(Span::styled("true", Style::default().fg(theme.syntax_keyword)));
                i += 4;
            }
            else if line[i..].starts_with("false") {
                spans.push(Span::styled("false", Style::default().fg(theme.syntax_keyword)));
                i += 5;
            }
            else if line[i..].starts_with("null") {
                spans.push(Span::styled("null", Style::default().fg(theme.fg_muted)));
                i += 4;
            }
            // 其他字符
            else {
                spans.push(Span::styled(c.to_string(), Style::default().fg(theme.fg_primary)));
                i += 1;
            }
        }

        lines.push(Line::from(spans));
    }

    lines
}

fn render_tree_view(f: &mut Frame, area: Rect, docs: &[String], theme: &Theme) {
    let mut lines = Vec::new();

    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            lines.push(Line::from("")); // 文档间空行
        }

        // 文档编号和展开箭头
        let doc_header = format!("⊢ Document {} ", i + 1);
        lines.push(Line::from(Span::styled(
            doc_header,
            Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
        )));

        // 解析并显示树形结构
        let tree_lines = parse_tree_lines(doc, theme, 1);
        lines.extend(tree_lines);
    }

    let text = ratatui::text::Text::from(lines);
    let paragraph = Paragraph::new(text).scroll((0, 0));

    f.render_widget(paragraph, area);
}

fn render_help_panel(f: &mut Frame, area: Rect, theme: &Theme) {
    let help_text = r#"Keyboard Shortcuts

  Ctrl+C       Quit application
  n / c       New connection (when query empty)
  Ctrl+E       Execute query
  Ctrl+Enter   Execute query (alternative)
  Tab          Cycle result view / connection fields
  ?            Toggle this help

  ← →          Move cursor left/right
  Home         Move to line start
  End          Move to line end
  Backspace    Delete character
  Esc          Clear query / Close dialogs"#;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
        ])
        .horizontal_margin(20)
        .vertical_margin(5)
        .split(area);

    let paragraph = Paragraph::new(help_text)
        .style(Style::default().fg(theme.fg_primary))
        .block(Block::default()
            .title("Help")
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(theme.border_type)
            .border_style(Style::default().fg(theme.border)));

    f.render_widget(paragraph, chunks[0]);
}

/// 渲染连接对话框
fn render_connection_dialog(f: &mut Frame, area: Rect, dialog: &ConnectionDialog, theme: &Theme) {
    if !dialog.visible {
        return;
    }

    debug_log(&format!("RENDER: name='{}', host='{}', port='{}', active_field={}",
        dialog.name, dialog.host, dialog.port, dialog.active_field));

    // 计算居中区域
    let width = 50u16;
    let height = 20u16;
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;
    let dialog_area = Rect::new(x, y, x + width, y + height);

    // 渲染半透明背景
    f.render_widget(Clear, dialog_area);

    // 构建对话框内容
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        " New Connection ",
        Style::default().fg(theme.syntax_keyword).add_modifier(ratatui::style::Modifier::BOLD),
    )));

    for (i, field) in CONN_FIELDS.iter().enumerate() {
        let is_active = i == dialog.active_field;
        let value = match i {
            0 => &dialog.name,
            1 => &dialog.host,
            2 => &dialog.port,
            3 => &dialog.username,
            4 => &dialog.password,
            5 => "[ Press Enter to Save ]",
            _ => "",
        };

        // 增强焦点指示器 - 使用光标符号和反显效果
        let (prefix, field_style, value_style) = if is_active {
            let cursor = "▮ ";
            let field_style = Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD);
            let value_style = Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::REVERSED);  // 反显效果
            (cursor, field_style, value_style)
        } else {
            let field_style = Style::default().fg(theme.fg_primary);
            let value_style = Style::default().fg(theme.accent);
            ("  ", field_style, value_style)
        };

        // 对于 Save 按钮使用特殊样式
        if i == 5 {
            lines.push(Line::from(vec![
                Span::raw(prefix),
                Span::styled(format!("{}: ", field), field_style),
                Span::styled(value, if is_active {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.fg_primary)
                }),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::raw(prefix),
                Span::styled(format!("{}: ", field), field_style),
                Span::styled(value, value_style),
            ]));
        }
    }

    let block = Block::default()
        .title(Title::from("Connection"))
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(theme.border_focused))
        .style(Style::default().bg(theme.bg_secondary));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme.fg_primary));

    f.render_widget(paragraph, dialog_area);
}

/// 解析JSON为树形结构行
#[allow(dead_code)]
fn parse_tree_lines(json: &str, theme: &Theme, indent_level: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let indent_str = "  ".repeat(indent_level);

    // 尝试解析JSON
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(json) {
        parse_json_value(&value, &indent_str, &mut lines, theme);
    } else {
        // 如果不是有效JSON，显示原始行
        for line in json.lines() {
            lines.push(Line::from(Span::styled(
                format!("{}  {}", indent_str, line),
                Style::default().fg(theme.fg_secondary),
            )));
        }
    }

    lines
}

/// 递归解析JSON值
fn parse_json_value(value: &serde_json::Value, prefix: &str, lines: &mut Vec<Line>, theme: &Theme) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, val) in map {
                let key_style = Style::default().fg(theme.syntax_keyword).add_modifier(Modifier::BOLD);
                match val {
                    serde_json::Value::Object(_) | serde_json::Value::Array(_) => {
                        lines.push(Line::from(vec![
                            Span::styled(format!("{}├─ ", prefix), Style::default().fg(theme.border)),
                            Span::styled(format!("{}:", key), key_style),
                        ]));
                        let new_prefix = format!("{}│ ", prefix);
                        parse_json_value(val, &new_prefix, lines, theme);
                    }
                    _ => {
                        let val_style = get_value_style(val, theme);
                        lines.push(Line::from(vec![
                            Span::styled(format!("{}├─ ", prefix), Style::default().fg(theme.border)),
                            Span::styled(format!("{}:", key), key_style),
                            Span::styled(format!(" {}", val), val_style),
                        ]));
                    }
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                let idx_style = Style::default().fg(theme.fg_muted);
                lines.push(Line::from(vec![
                    Span::styled(format!("{}[{}]", prefix, i), idx_style),
                ]));
                let new_prefix = format!("{}  ", prefix);
                parse_json_value(item, &new_prefix, lines, theme);
            }
        }
        _ => {
            let style = get_value_style(value, theme);
            lines.push(Line::from(Span::styled(
                format!("{}{}", prefix, value),
                style,
            )));
        }
    }
}

/// 根据JSON值类型返回样式
fn get_value_style(value: &serde_json::Value, theme: &Theme) -> Style {
    match value {
        serde_json::Value::String(_) => Style::default().fg(theme.syntax_string),
        serde_json::Value::Number(_) => Style::default().fg(theme.syntax_number),
        serde_json::Value::Bool(b) => {
            if *b {
                Style::default().fg(theme.syntax_keyword)
            } else {
                Style::default().fg(theme.syntax_keyword)
            }
        }
        serde_json::Value::Null => Style::default().fg(theme.fg_muted),
        _ => Style::default().fg(theme.fg_primary),
    }
}

fn execute_query(app: &Arc<App>) {
    let query = app.get_query();

    if query.is_empty() {
        return;
    }

    // 解析查询获取数据库和集合
    let (db, coll) = parse_query(&query);

    // 更新当前数据库和集合
    *app.current_db.write().unwrap() = db.clone();
    *app.current_collection.write().unwrap() = coll.clone();

    // 设置执行中状态
    *app.documents.write().unwrap() = vec!["Executing query...".to_string()];
    *app.error.write().unwrap() = None;
    *app.total.write().unwrap() = 1;
    *app.execution_time_ms.write().unwrap() = 0;
    *app.current_page.write().unwrap() = 0;

    // 模拟查询结果
    let result_doc = format!(
        "Query: {}\n\nDatabase: {:?}\nCollection: {:?}\n\n[Note: Full MongoDB execution requires a connection]\n\nUse F2 or 'n' to add a new MongoDB connection.",
        query,
        db,
        coll
    );

    *app.documents.write().unwrap() = vec![result_doc];
    *app.total.write().unwrap() = 1;
    *app.execution_time_ms.write().unwrap() = 10;
}

fn parse_query(query: &str) -> (Option<String>, Option<String>) {
    let query = query.trim();

    for method in &[".find", ".findOne", ".insert", ".insertOne", ".insertMany",
                    ".update", ".updateOne", ".updateMany", ".delete", ".deleteOne", ".deleteMany",
                    ".aggregate", ".count", ".distinct"] {
        if let Some(pos) = query.find(method) {
            let prefix = &query[..pos];
            if let Some(dot_pos) = prefix.find('.') {
                return (Some(prefix[..dot_pos].to_string()), Some(prefix[dot_pos + 1..].to_string()));
            }
        }
    }

    // 尝试简单格式: db.collection.method
    if query.starts_with("db.") {
        if let Some(dot_pos) = query[3..].find('.') {
            let db_name = &query[3..3 + dot_pos];
            let rest = &query[3 + dot_pos + 1..];
            for method in &["find", "findOne", "insert", "update", "delete", "aggregate", "count", "distinct"] {
                if let Some(method_pos) = rest.find(method) {
                    let coll_name = &rest[..method_pos];
                    return (Some(db_name.to_string()), Some(coll_name.to_string()));
                }
            }
        }
    }

    (None, None)
}