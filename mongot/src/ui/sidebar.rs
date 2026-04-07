//! 侧边栏组件

use mongot_core::explorer::{CollectionInfo, DatabaseInfo};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, List, ListItem, ListState, StatefulWidget, Widget},
};

/// 侧边栏状态
pub struct SidebarState {
    pub list_state: ListState,
    pub items: Vec<SidebarItem>,
    pub expanded_items: std::collections::HashSet<String>,
}

/// 侧边栏项目
#[derive(Debug, Clone)]
pub struct SidebarItem {
    pub id: String,
    pub name: String,
    pub item_type: SidebarItemType,
    pub expanded: bool,
    pub children: Vec<SidebarItem>,
    pub path: Vec<String>,
}

/// 侧边栏项目类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarItemType {
    Server,
    Database,
    Collection,
    Index,
    Connection,
}

impl SidebarItem {
    pub fn server(name: &str) -> Self {
        Self {
            id: format!("server:{}", name),
            name: name.to_string(),
            item_type: SidebarItemType::Server,
            expanded: false,
            children: Vec::new(),
            path: vec![name.to_string()],
        }
    }

    pub fn database(name: &str) -> Self {
        Self {
            id: format!("db:{}", name),
            name: name.to_string(),
            item_type: SidebarItemType::Database,
            expanded: false,
            children: Vec::new(),
            path: vec![name.to_string()],
        }
    }

    pub fn collection(name: &str) -> Self {
        Self {
            id: format!("coll:{}", name),
            name: name.to_string(),
            item_type: SidebarItemType::Collection,
            expanded: false,
            children: Vec::new(),
            path: vec![name.to_string()],
        }
    }

    pub fn connection(name: &str) -> Self {
        Self {
            id: format!("conn:{}", name),
            name: name.to_string(),
            item_type: SidebarItemType::Connection,
            expanded: false,
            children: Vec::new(),
            path: vec![name.to_string()],
        }
    }

    pub fn with_path(mut self, path: Vec<String>) -> Self {
        self.path = path;
        self
    }

    fn icon(&self) -> &str {
        match self.item_type {
            SidebarItemType::Server => "🖥",
            SidebarItemType::Database => "📁",
            SidebarItemType::Collection => "📋",
            SidebarItemType::Index => "🔑",
            SidebarItemType::Connection => "🔗",
        }
    }

    fn prefix(&self) -> &str {
        if self.children.is_empty() {
            "  "
        } else if self.expanded {
            "▼ "
        } else {
            "▶ "
        }
    }
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            list_state: ListState::default(),
            items: vec![
                SidebarItem::connection("Local"),
                SidebarItem::connection("Atlas"),
            ],
            expanded_items: std::collections::HashSet::new(),
        }
    }
}

impl SidebarState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn select(&mut self, index: Option<usize>) {
        self.list_state.select(index);
    }

    pub fn selected(&self) -> Option<usize> {
        self.list_state.selected()
    }

    pub fn toggle_expand(&mut self, index: usize) {
        if let Some(item) = self.items.get_mut(index) {
            item.expanded = !item.expanded;
            let id = item.id.clone();
            if item.expanded {
                self.expanded_items.insert(id);
            } else {
                self.expanded_items.remove(&id);
            }
        }
    }

    /// 从数据库信息更新侧边栏
    pub fn update_with_databases(&mut self, databases: Vec<DatabaseInfo>) {
        // 保留连接项，更新数据库
        let connections: Vec<_> = self.items.iter()
            .filter(|i| i.item_type == SidebarItemType::Connection)
            .cloned()
            .collect();

        self.items.clear();

        for conn in connections {
            let mut conn_item = conn;
            if conn_item.name == "Local" {
                // 为 Local 连接添加数据库
                let mut db_items = Vec::new();
                for db in &databases {
                    let mut db_item = SidebarItem::database(&db.name);
                    db_item.expanded = self.expanded_items.contains(&db_item.id);
                    db_items.push(db_item);
                }
                conn_item.children = db_items;
                conn_item.expanded = true;
            }
            self.items.push(conn_item);
        }
    }

    /// 获取所有可见项目 (扁平化树)
    pub fn flatten(&self) -> Vec<&SidebarItem> {
        let mut result = Vec::new();
        for item in &self.items {
            result.push(item);
            if item.expanded {
                Self::flatten_children(item, &mut result);
            }
        }
        result
    }

    fn flatten_children(item: &SidebarItem, result: &mut Vec<&SidebarItem>) {
        for child in &item.children {
            result.push(child);
            if child.expanded {
                Self::flatten_children(child, result);
            }
        }
    }

    /// 获取当前选中的项目
    pub fn selected_item(&self) -> Option<&SidebarItem> {
        let selected = self.list_state.selected()?;
        let flattened = self.flatten();
        flattened.get(selected).copied()
    }

    /// 添加连接
    pub fn add_connection(&mut self, name: &str) {
        let conn = SidebarItem::connection(name);
        self.items.push(conn);
    }

    /// 移除连接
    pub fn remove_connection(&mut self, name: &str) {
        self.items.retain(|i| !(i.item_type == SidebarItemType::Connection && i.name == name));
    }

    /// 更新连接的数据库
    pub fn update_connection_databases(&mut self, conn_name: &str, databases: Vec<DatabaseInfo>) {
        for item in &mut self.items {
            if item.item_type == SidebarItemType::Connection && item.name == conn_name {
                let mut db_items = Vec::new();
                for db in databases {
                    let mut db_item = SidebarItem::database(&db.name);
                    db_item.expanded = self.expanded_items.contains(&db_item.id);
                    db_items.push(db_item);
                }
                item.children = db_items;
                item.expanded = true;
                break;
            }
        }
    }
}

/// 侧边栏组件
pub struct Sidebar<'a> {
    state: &'a SidebarState,
    title: &'a str,
}

impl<'a> Sidebar<'a> {
    pub fn new(state: &'a SidebarState) -> Self {
        Self {
            state,
            title: "Connections",
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }
}

impl<'a> Widget for Sidebar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // 获取扁平化的项目列表
        let items = self.get_all_items();

        let list_items: Vec<ListItem> = items
            .iter()
            .map(|(indent, item)| {
                let prefix = "  ".repeat(*indent);
                let content = Line::from(vec![
                    Span::raw(prefix),
                    Span::raw(item.prefix()),
                    Span::raw(item.icon()),
                    Span::raw(" "),
                    Span::raw(&item.name),
                ]);
                ListItem::new(content)
            })
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .title(self.title)
                    .borders(ratatui::widgets::Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .style(Style::default().fg(Color::White))
            .highlight_style(Style::default().fg(Color::LightGreen).bg(Color::DarkGray));

        list.render(area, buf, &mut self.state.list_state.clone());
    }
}

impl<'a> Sidebar<'a> {
    /// 获取所有要显示的项目 (带缩进深度)
    fn get_all_items(&self) -> Vec<(usize, &SidebarItem)> {
        let mut result = Vec::new();
        for item in &self.state.items {
            result.push((0, item));
            if item.expanded {
                Self::collect_children(item, 1, &mut result);
            }
        }
        result
    }

    fn collect_children(item: &SidebarItem, depth: usize, result: &mut Vec<(usize, &SidebarItem)>) {
        for child in &item.children {
            result.push((depth, child));
            if child.expanded {
                Self::collect_children(child, depth + 1, result);
            }
        }
    }
}