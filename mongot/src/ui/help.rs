//! 帮助面板组件

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
    Frame,
};

/// 帮助面板组件
pub struct HelpPanel<'a> {
    title: &'a str,
}

impl<'a> HelpPanel<'a> {
    pub fn new() -> Self {
        Self { title: "Help" }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
}

impl Default for HelpPanel<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Widget for HelpPanel<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < 40 || area.height < 10 {
            // 区域太小不渲染
            return;
        }

        let help_text = vec![
            Line::from(Span::styled("Keyboard Shortcuts", Style::default().fg(Color::LightGreen).bold())),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+N", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("New connection"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+D", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Disconnect"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+R", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Refresh"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+E", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Execute query"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+Enter", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Execute query (alternate)"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+B", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Toggle sidebar"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Tab", Style::default().fg(Color::LightYellow)),
                Span::raw("   "),
                Span::raw("Next focus area"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Alt+1", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Table view"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Alt+2", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("JSON view"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Alt+3", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Tree view"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+Z", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Undo"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+Y", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Redo"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+H", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Query history"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+P", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Command palette"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("?", Style::default().fg(Color::LightYellow)),
                Span::raw("    "),
                Span::raw("Toggle help"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Esc", Style::default().fg(Color::LightYellow)),
                Span::raw("   "),
                Span::raw("Close dialog / Clear"),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled("Ctrl+C", Style::default().fg(Color::LightYellow)),
                Span::raw("  "),
                Span::raw("Quit"),
            ]),
        ];

        let block = Block::default()
            .title(self.title)
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(Style::default().bg(Color::Black).fg(Color::White));

        let inner_area = block.inner(area);
        block.render(area, buf);

        Paragraph::new(help_text)
            .style(Style::default().fg(Color::White))
            .render(inner_area, buf);
    }
}

/// 渲染帮助面板
pub fn render_help_panel(frame: &mut Frame, area: Rect) {
    let panel = HelpPanel::new();
    panel.render(area, frame.buffer_mut());
}