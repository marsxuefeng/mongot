//! 结果展示组件

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Paragraph, Table, TableState, Widget, Row},
    Frame,
};

/// 结果展示模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResultViewMode {
    #[default]
    Table,
    Json,
    Tree,
}

/// 结果状态
#[derive(Debug, Clone)]
pub struct ResultState {
    pub documents: Vec<String>,
    pub view_mode: ResultViewMode,
    pub current_page: usize,
    pub page_size: usize,
    pub total: usize,
    pub error: Option<String>,
    pub execution_time_ms: u64,
}

impl Default for ResultState {
    fn default() -> Self {
        Self {
            documents: Vec::new(),
            view_mode: ResultViewMode::Table,
            current_page: 0,
            page_size: 20,
            total: 0,
            error: None,
            execution_time_ms: 0,
        }
    }
}

impl ResultState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_documents(documents: Vec<String>) -> Self {
        let total = documents.len();
        Self {
            documents,
            total,
            ..Default::default()
        }
    }

    pub fn set_error(&mut self, error: String) {
        self.error = Some(error);
    }

    pub fn set_documents(&mut self, documents: Vec<String>) {
        self.documents = documents;
        self.total = self.documents.len();
        self.error = None;
    }

    pub fn total_pages(&self) -> usize {
        (self.total + self.page_size - 1) / self.page_size
    }

    pub fn current_documents(&self) -> &[String] {
        let start = self.current_page * self.page_size;
        let end = (start + self.page_size).min(self.total);
        &self.documents[start..end]
    }

    pub fn next_page(&mut self) {
        if self.current_page < self.total_pages() - 1 {
            self.current_page += 1;
        }
    }

    pub fn prev_page(&mut self) {
        if self.current_page > 0 {
            self.current_page -= 1;
        }
    }

    pub fn toggle_view_mode(&mut self) {
        self.view_mode = match self.view_mode {
            ResultViewMode::Table => ResultViewMode::Json,
            ResultViewMode::Json => ResultViewMode::Tree,
            ResultViewMode::Tree => ResultViewMode::Table,
        };
    }
}

/// 结果展示组件
pub struct ResultView<'a> {
    state: &'a ResultState,
    title: &'a str,
}

impl<'a> ResultView<'a> {
    pub fn new(state: &'a ResultState) -> Self {
        Self {
            state,
            title: "Results",
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
}

impl<'a> Widget for ResultView<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // 渲染标题栏
        let title = format!(
            "{} ({}/{}) [{}]",
            self.title,
            self.state.current_page + 1,
            self.state.total_pages().max(1),
            format!("{:?}", self.state.view_mode).to_lowercase()
        );

        let block = Block::default()
            .title(title)
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(BorderType::Rounded);

        let inner_area = block.inner(area);
        block.render(area, buf);

        if inner_area.width == 0 || inner_area.height == 0 {
            return;
        }

        // 显示错误
        if let Some(ref error) = self.state.error {
            let error_text = Line::from(Span::styled(
                format!("Error: {}", error),
                Style::default().fg(Color::Red),
            ));
            Paragraph::new(error_text)
                .style(Style::default().fg(Color::Red))
                .render(inner_area, buf);
            return;
        }

        // 显示空结果
        if self.state.documents.is_empty() {
            let empty_text = Line::from(Span::styled(
                "No results. Execute a query to see results here.",
                Style::default().fg(Color::DarkGray),
            ));
            Paragraph::new(empty_text)
                .style(Style::default().fg(Color::DarkGray))
                .render(inner_area, buf);
            return;
        }

        // 根据视图模式渲染
        match self.state.view_mode {
            ResultViewMode::Table => self.render_table(inner_area, buf),
            ResultViewMode::Json => self.render_json(inner_area, buf),
            ResultViewMode::Tree => self.render_tree(inner_area, buf),
        }
    }
}

impl<'a> ResultView<'a> {
    fn render_table(&self, area: Rect, buf: &mut Buffer) {
        let documents = self.state.current_documents();

        // 简单的表格渲染 - 每行显示一个文档
        let rows: Vec<Row> = documents
            .iter()
            .enumerate()
            .map(|(i, doc)| {
                // 截断过长的文档
                let display = if doc.len() > area.width as usize - 5 {
                    format!("{}...", &doc[..(area.width as usize - 8)])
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
            .style(Style::default().fg(Color::White))
            .header_style(Style::default().fg(Color::LightGreen).bg(Color::DarkGray));

        table.render(area, buf);
    }

    fn render_json(&self, area: Rect, buf: &mut Buffer) {
        let documents = self.state.current_documents();
        let mut lines = Vec::new();

        for (i, doc) in documents.iter().enumerate() {
            if i > 0 {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                format!("{}. {}", i + 1, doc),
                Style::default().fg(Color::LightCyan),
            )));
        }

        let text = Text::from(lines);
        let paragraph = Paragraph::new(text)
            .scroll((0, 0))
            .wrap();

        paragraph.render(area, buf);
    }

    fn render_tree(&self, area: Rect, buf: &mut Buffer) {
        let documents = self.state.current_documents();
        let mut lines = Vec::new();

        for (i, doc) in documents.iter().enumerate() {
            if i > 0 {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                format!("▼ {}", doc),
                Style::default().fg(Color::LightGreen),
            )));
        }

        let text = Text::from(lines);
        let paragraph = Paragraph::new(text)
            .scroll((0, 0));

        paragraph.render(area, buf);
    }
}

/// 简单的结果渲染辅助函数
pub fn render_result_simple(frame: &mut Frame, area: Rect, state: &ResultState, title: &str) {
    let view = ResultView::new(state).title(title);
    view.render(area, frame.buffer_mut());
}