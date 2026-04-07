//! 布局定义

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    Frame,
};

/// 应用布局区域
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutArea {
    Sidebar,
    Editor,
    Result,
    Status,
    Help,
}

/// 默认布局约束
pub fn default_constraints() -> Vec<Constraint> {
    vec![
        Constraint::Length(3),  // 状态栏
        Constraint::Min(10),    // 主内容区域
    ]
}

/// 主内容区域约束 (水平分割: 侧边栏 + 编辑器/结果)
pub fn main_constraints() -> Vec<Constraint> {
    vec![
        Constraint::Percentage(25),  // 侧边栏
        Constraint::Min(30),         // 主内容
    ]
}

/// 垂直分割约束 (编辑器 + 结果)
pub fn content_constraints() -> Vec<Constraint> {
    vec![
        Constraint::Percentage(40),  // 编辑器
        Constraint::Min(20),         // 结果区
    ]
}

/// 计算布局区域
pub fn get_layout_areas(frame: &Frame) -> LayoutAreas {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(default_constraints())
        .split(frame.area());

    let status_area = chunks[0];
    let main_area = chunks[1];

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(main_constraints())
        .split(main_area);

    let sidebar_area = main_chunks[0];
    let content_area = main_chunks[1];

    let content_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(content_constraints())
        .split(content_area);

    let editor_area = content_chunks[0];
    let result_area = content_chunks[1];

    LayoutAreas {
        status: status_area,
        sidebar: sidebar_area,
        editor: editor_area,
        result: result_area,
    }
}

/// 布局区域集合
#[derive(Debug, Clone)]
pub struct LayoutAreas {
    pub status: Rect,
    pub sidebar: Rect,
    pub editor: Rect,
    pub result: Rect,
}

/// 布局样式
#[derive(Debug, Clone, Default)]
pub struct LayoutStyle {
    pub sidebar_style: Style,
    pub editor_style: Style,
    pub result_style: Style,
    pub status_style: Style,
}

impl LayoutStyle {
    pub fn dark() -> Self {
        use ratatui::style::Color;
        Self {
            sidebar_style: Style::default().bg(Color::DarkGray),
            editor_style: Style::default().bg(Color::Black),
            result_style: Style::default().bg(Color::Black),
            status_style: Style::default().bg(Color::DarkGray),
        }
    }
}