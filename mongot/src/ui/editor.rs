//! 查询编辑器组件

use mongot_core::query::autocomplete::{Autocompleter, Completion, CompletionType};
use mongot_core::query::highlighter::{SyntaxHighlighter, HighlightStyle};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, List, ListItem, Paragraph, Widget},
    Frame,
};

/// 补全弹窗位置
#[derive(Debug, Clone)]
pub struct CompletionPopup {
    pub items: Vec<Completion>,
    pub selected_index: usize,
    pub position: (u16, u16),  // (x, y) 屏幕位置
}

impl CompletionPopup {
    pub fn new(items: Vec<Completion>, position: (u16, u16)) -> Self {
        Self {
            selected_index: 0,
            items,
            position,
        }
    }

    pub fn selected(&self) -> Option<&Completion> {
        self.items.get(self.selected_index)
    }

    pub fn move_up(&mut self) {
        if !self.items.is_empty() {
            self.selected_index = self.selected_index.saturating_sub(1);
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index < self.items.len() - 1 {
            self.selected_index += 1;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
}

/// 补全类型对应的显示颜色
fn completion_type_color(ctype: CompletionType) -> Color {
    match ctype {
        CompletionType::Keyword => Color::LightCyan,
        CompletionType::Collection => Color::Green,
        CompletionType::Field => Color::Yellow,
        CompletionType::Function => Color::LightBlue,
        CompletionType::Template => Color::LightMagenta,
        CompletionType::History => Color::DarkGray,
    }
}

/// 将 HighlightStyle 转换为 ratatui 颜色
fn highlight_style_to_color(style: HighlightStyle) -> Color {
    match style {
        HighlightStyle::Keyword => Color::LightCyan,
        HighlightStyle::String => Color::LightGreen,
        HighlightStyle::Number => Color::LightMagenta,
        HighlightStyle::Comment => Color::DarkGray,
        HighlightStyle::Operator => Color::Yellow,
        HighlightStyle::Variable => Color::Cyan,
        HighlightStyle::Function => Color::LightBlue,
        HighlightStyle::Object => Color::LightYellow,
        HighlightStyle::Property => Color::Green,
        HighlightStyle::Error => Color::Red,
        HighlightStyle::Plain => Color::White,
    }
}

/// 编辑器状态
#[derive(Debug, Clone)]
pub struct EditorState {
    pub content: String,
    pub cursor_position: usize,
    pub scroll_offset: (u16, u16),
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            content: String::new(),
            cursor_position: 0,
            scroll_offset: (0, 0),
        }
    }
}

impl EditorState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_content(content: &str) -> Self {
        Self {
            content: content.to_string(),
            cursor_position: content.len(),
            scroll_offset: (0, 0),
        }
    }

    pub fn insert_char(&mut self, c: char) {
        let pos = self.cursor_position.min(self.content.len());
        self.content.insert(pos, c);
        self.cursor_position += 1;
    }

    pub fn delete_char(&mut self) {
        if self.cursor_position > 0 && !self.content.is_empty() {
            let pos = self.cursor_position - 1;
            self.content.remove(pos);
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor_position > 0 {
            self.cursor_position -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor_position < self.content.len() {
            self.cursor_position += 1;
        }
    }

    pub fn move_cursor_to_start(&mut self) {
        self.cursor_position = 0;
    }

    pub fn move_cursor_to_end(&mut self) {
        self.cursor_position = self.content.len();
    }

    pub fn current_line(&self) -> usize {
        self.content[..self.cursor_position].matches('\n').count()
    }

    pub fn current_column(&self) -> usize {
        let line_start = self.content[..self.cursor_position].rfind('\n').map(|p| p + 1).unwrap_or(0);
        self.cursor_position - line_start
    }

    /// 获取自动补全建议
    pub fn get_completions(&self) -> Vec<Completion> {
        Autocompleter::get_suggestions(&self.content, self.cursor_position)
    }

    /// 获取当前单词
    pub fn current_word(&self) -> &str {
        let current_line = self.current_line();
        let lines: Vec<&str> = self.content.lines().collect();
        if current_line < lines.len() {
            let line = lines[current_line];
            let col = self.current_column();
            let start = line[..col.min(line.len())].rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|p| p + 1).unwrap_or(0);
            &line[start..col.min(line.len())]
        } else {
            ""
        }
    }
}

/// 查询编辑器组件
pub struct Editor<'a> {
    state: &'a EditorState,
    title: &'a str,
}

impl<'a> Editor<'a> {
    pub fn new(state: &'a EditorState) -> Self {
        Self {
            state,
            title: "Query Editor",
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    /// 使用语法高亮渲染单行文本
    fn highlight_line(line: &str) -> Line<'static> {
        let spans = SyntaxHighlighter::highlight(line);
        let chars: Vec<char> = line.chars().collect();

        if spans.is_empty() {
            return Line::from(Span::styled(line, Style::default().fg(Color::White)));
        }

        let mut result_spans: Vec<Span<'static>> = Vec::new();
        let mut last_end = 0;

        for span in spans {
            // 添加高亮前的纯文本
            if span.start > last_end {
                let plain_text: String = chars[last_end..span.start].iter().collect();
                if !plain_text.is_empty() {
                    result_spans.push(Span::styled(plain_text, Style::default().fg(Color::White)));
                }
            }

            // 添加高亮部分
            if span.end <= chars.len() {
                let highlighted_text: String = chars[span.start..span.end].iter().collect();
                result_spans.push(Span::styled(
                    highlighted_text,
                    Style::default().fg(highlight_style_to_color(span.style)),
                ));
            }

            last_end = span.end;
        }

        // 添加最后剩余的纯文本
        if last_end < chars.len() {
            let remaining: String = chars[last_end..].iter().collect();
            if !remaining.is_empty() {
                result_spans.push(Span::styled(remaining, Style::default().fg(Color::White)));
            }
        }

        Line::from(result_spans)
    }

    fn render_editor_content(&self, area: Rect, buf: &mut Buffer) {
        let content = &self.state.content;
        let lines: Vec<Line> = content.lines().map(Self::highlight_line).collect();

        // 如果内容为空，显示占位符
        if content.is_empty() {
            let placeholder = Line::from(Span::styled(
                "Enter MongoDB query (e.g., db.users.find({})",
                Style::default().fg(Color::DarkGray),
            ));
            let para = Paragraph::new(placeholder)
                .block(Block::default().title(self.title).borders(ratatui::widgets::Borders::ALL).border_type(BorderType::Rounded));
            para.render(area, buf);
            return;
        }

        let text = Text::from(lines);
        let paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .title(self.title)
                    .borders(ratatui::widgets::Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .style(Style::default().bg(Color::Black).fg(Color::White))
            .scroll(self.state.scroll_offset);

        paragraph.render(area, buf);

        // 渲染光标
        let cursor_line = self.state.current_line() as u16;
        let cursor_col = self.state.current_column() as u16;

        if area.contains((cursor_col + 1, cursor_line + 1)) {
            let cursor_x = area.x + 1 + cursor_col.min(area.width.saturating_sub(2));
            let cursor_y = area.y + 1 + cursor_line.min(area.height.saturating_sub(2));

            if cursor_x < area.x + area.width && cursor_y < area.y + area.height {
                buf.get_mut(cursor_x, cursor_y).set_char('█');
                buf.get_mut(cursor_x, cursor_y).set_style(Style::default().fg(Color::LightGreen).bg(Color::DarkGray));
            }
        }
    }
}

impl<'a> Widget for Editor<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height < 3 {
            return;
        }

        self.render_editor_content(area, buf);
    }
}

/// 渲染补全弹窗
pub fn render_completion_popup(frame: &mut Frame, popup: &CompletionPopup) {
    if popup.is_empty() {
        return;
    }

    // 计算弹窗大小
    let item_count = popup.items.len().min(10);  // 最多显示10项
    let max_width = popup.items.iter()
        .map(|c| c.display_text.len())
        .max()
        .unwrap_or(20)
        .min(50)  // 最大宽度50
        .max(20);

    let (x, y) = popup.position;
    let width = (max_width + 4) as u16;
    let height = (item_count + 1) as u16;  // +1 用于标题

    // 确保弹窗在屏幕内
    let area = Rect::new(
        x.min(frame.area().width.saturating_sub(width)),
        y.min(frame.area().height.saturating_sub(height)),
        width,
        height,
    );

    // 创建列表项
    let items: Vec<ListItem> = popup.items.iter().take(10).enumerate().map(|(i, completion)| {
        let style = if i == popup.selected_index {
            Style::default().fg(Color::Black).bg(Color::LightGreen)
        } else {
            Style::default().fg(completion_type_color(completion.completion_type))
        };
        ListItem::new(Span::styled(&completion.display_text, style))
    }).collect();

    let list = List::new(items)
        .block(Block::default()
            .title("Completions")
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(BorderType::Rounded))
        .style(Style::default().fg(Color::White));

    list.render(area, frame.buffer_mut());
}

/// 简单的编辑器渲染 (不包含光标)
pub fn render_editor_simple(frame: &mut Frame, area: Rect, state: &EditorState, title: &str) {
    let editor = Editor::new(state).title(title);
    editor.render(area, frame.buffer_mut());
}