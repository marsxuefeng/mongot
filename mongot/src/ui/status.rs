//! 状态栏组件

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

/// 连接状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionStatus {
    #[default]
    Disconnected,
    Connecting,
    Connected,
    Error,
}

/// 状态栏数据
#[derive(Debug, Clone)]
pub struct StatusBarData {
    pub connection_status: ConnectionStatus,
    pub connection_name: Option<String>,
    pub database: Option<String>,
    pub collection: Option<String>,
    pub query_time_ms: Option<u64>,
    pub document_count: Option<usize>,
    pub help_visible: bool,
}

impl Default for StatusBarData {
    fn default() -> Self {
        Self {
            connection_status: ConnectionStatus::Disconnected,
            connection_name: None,
            database: None,
            collection: None,
            query_time_ms: None,
            document_count: None,
            help_visible: false,
        }
    }
}

impl StatusBarData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn connected(name: &str) -> Self {
        Self {
            connection_status: ConnectionStatus::Connected,
            connection_name: Some(name.to_string()),
            ..Default::default()
        }
    }

    pub fn set_database(&mut self, db: &str) {
        self.database = Some(db.to_string());
    }

    pub fn set_collection(&mut self, coll: &str) {
        self.collection = Some(coll.to_string());
    }
}

/// 状态栏组件
pub struct StatusBar<'a> {
    data: &'a StatusBarData,
}

impl<'a> StatusBar<'a> {
    pub fn new(data: &'a StatusBarData) -> Self {
        Self { data }
    }

    fn build_content(&self) -> Line<'a> {
        let mut spans = Vec::new();

        // 连接状态
        let status_text = match self.data.connection_status {
            ConnectionStatus::Disconnected => ("● Disconnected", Color::DarkGray),
            ConnectionStatus::Connecting => ("● Connecting...", Color::Yellow),
            ConnectionStatus::Connected => ("● Connected", Color::Green),
            ConnectionStatus::Error => ("● Error", Color::Red),
        };
        spans.push(Span::styled(status_text.0, Style::default().fg(status_text.1)));

        // 连接名称
        if let Some(ref name) = self.data.connection_name {
            spans.push(Span::raw(" | "));
            spans.push(Span::raw(name));
        }

        // 数据库/集合
        if let Some(ref db) = self.data.database {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(db, Style::default().fg(Color::LightCyan)));
            if let Some(ref coll) = self.data.collection {
                spans.push(Span::raw("."));
                spans.push(Span::styled(coll, Style::default().fg(Color::LightGreen)));
            }
        }

        // 查询时间
        if let Some(time) = self.data.query_time_ms {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(format!("{}ms", time), Style::default().fg(Color::LightYellow)));
        }

        // 文档数
        if let Some(count) = self.data.document_count {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(format!("{} docs", count), Style::default().fg(Color::LightBlue)));
        }

        // 帮助提示
        if self.data.help_visible {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled("? Help", Style::default().fg(Color::DarkGray)));
        }

        Line::from(spans)
    }
}

impl<'a> Widget for StatusBar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let content = self.build_content();

        let paragraph = Paragraph::new(content)
            .block(
                Block::default()
                    .borders(ratatui::widgets::Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .style(Style::default().bg(Color::DarkGray).fg(Color::White));

        paragraph.render(area, buf);
    }
}

/// 简单的状态栏渲染
pub fn render_status_bar(frame: &mut Frame, area: Rect, data: &StatusBarData) {
    let status_bar = StatusBar::new(data);
    status_bar.render(area, frame.buffer_mut());
}