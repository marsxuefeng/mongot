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
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tracing_subscriber::{fmt, EnvFilter};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

use theme::{Theme, ThemeMode};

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
            connection_dialog: RwLock::new(ConnectionDialog::new()),
        }
    }

    fn toggle_connection_dialog(&self) {
        let mut dialog = self.connection_dialog.write().unwrap();
        dialog.toggle();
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
                if app.is_connection_dialog_visible() {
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
                    // Enter: 保存连接
                    if key.code == KeyCode::Enter {
                        let dialog = app.connection_dialog.read().unwrap();
                        if dialog.active_field == 5 { // Save
                            let msg = format!("Connecting to {}:{}...", dialog.host, dialog.port);
                            *app.documents.write().unwrap() = vec![msg];
                            *app.connected.write().unwrap() = true;
                        }
                        app.toggle_connection_dialog();
                        continue;
                    }
                    // 字符输入到活动字段
                    if let KeyCode::Char(c) = key.code {
                        let mut dialog = app.connection_dialog.write().unwrap();
                        match dialog.active_field {
                            0 => dialog.name.push(c),
                            1 => dialog.host.push(c),
                            2 => dialog.port.push(c),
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
                        if query.is_empty() {
                            app.toggle_connection_dialog();
                        } else {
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
    let items = vec![
        ListItem::new(Line::from(Span::raw("○ Local"))),
        ListItem::new(Line::from(Span::raw("○ Atlas"))),
        ListItem::new(Line::from(Span::raw(""))),
        ListItem::new(Line::from(Span::styled("+ New Connection", Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)))),
    ];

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

    // 构建标题
    let title = format!(
        "Results [{}] ({}/{})",
        format!("{:?}", view_mode).to_lowercase(),
        current_page + 1,
        total_pages.max(1)
    );

    let block = Block::default()
        .title(title)
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(theme.border_type)
        .border_style(Style::default().fg(theme.border));

    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    // 显示错误
    if let Some(ref e) = *error {
        let error_text = Line::from(Span::styled(
            format!("Error: {}", e),
            Style::default().fg(theme.error),
        ));
        f.render_widget(Paragraph::new(error_text).style(Style::default().fg(theme.error)), inner);
        return;
    }

    // 显示空结果
    if docs.is_empty() {
        let empty_text = Line::from(Span::styled(
            "No results. Execute a query to see results here.",
            Style::default().fg(theme.fg_muted),
        ));
        f.render_widget(Paragraph::new(empty_text).style(Style::default().fg(theme.fg_muted)), inner);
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
            Row::new(vec![format!("{}", i + 1), display])
        })
        .collect();

    if rows.is_empty() {
        return;
    }

    let table = Table::new(rows, [Constraint::Length(5), Constraint::Min(10)])
        .block(Block::default())
        .style(Style::default().fg(theme.fg_primary));

    f.render_widget(table, area);
}

fn render_json_view(f: &mut Frame, area: Rect, docs: &[String], theme: &Theme) {
    let mut lines = Vec::new();

    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(
            format!("{}. {}", i + 1, doc),
            Style::default().fg(theme.syntax_keyword),
        )));
    }

    let text = ratatui::text::Text::from(lines);
    let paragraph = Paragraph::new(text).scroll((0, 0));

    f.render_widget(paragraph, area);
}

fn render_tree_view(f: &mut Frame, area: Rect, docs: &[String], theme: &Theme) {
    let mut lines = Vec::new();

    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            lines.push(Line::from(""));
        }
        // 简单的树形缩进
        let indented: Vec<Line> = doc
            .lines()
            .enumerate()
            .map(|(j, line)| {
                if j == 0 {
                    Line::from(Span::styled(
                        format!("▼ {}", line),
                        Style::default().fg(theme.accent),
                    ))
                } else {
                    Line::from(Span::styled(
                        format!("  {}", line),
                        Style::default().fg(theme.fg_primary),
                    ))
                }
            })
            .collect();
        lines.extend(indented);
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
        let value = match i {
            0 => &dialog.name,
            1 => &dialog.host,
            2 => &dialog.port,
            3 => &dialog.username,
            4 => &dialog.password,
            5 => "[ Press Enter to Save ]",
            _ => "",
        };

        let prefix = if i == dialog.active_field { "▶ " } else { "  " };
        let style = if i == dialog.active_field {
            Style::default().fg(theme.syntax_object)
        } else {
            Style::default().fg(theme.fg_primary)
        };

        lines.push(Line::from(vec![
            Span::raw(prefix),
            Span::styled(format!("{}: ", field), style),
            Span::styled(value, Style::default().fg(theme.accent)),
        ]));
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