//! 结果格式化

/// 视图模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    #[default]
    Table,
    Json,
    Tree,
}

/// 分页信息
#[derive(Debug, Clone)]
pub struct Pagination {
    pub current_page: u32,
    pub page_size: u32,
    pub total_count: Option<i64>,
    pub total_pages: Option<u32>,
    pub offset: u64,
}

impl Pagination {
    pub fn new(page: u32, page_size: u32) -> Self {
        Self {
            current_page: page,
            page_size,
            total_count: None,
            total_pages: None,
            offset: (page.saturating_sub(1)) as u64 * page_size as u64,
        }
    }

    pub fn next_page(&self) -> Self {
        Self {
            current_page: self.current_page + 1,
            ..*self
        }
    }

    pub fn prev_page(&self) -> Self {
        Self {
            current_page: self.current_page.saturating_sub(1).max(1),
            ..*self
        }
    }

    pub fn first_page(&self) -> Self {
        Self {
            current_page: 1,
            ..*self
        }
    }

    pub fn last_page(&self, total: i64) -> Self {
        let total_pages = ((total as f64) / (self.page_size as f64)).ceil() as u32;
        Self {
            current_page: total_pages.max(1),
            total_count: Some(total),
            total_pages: Some(total_pages),
            ..*self
        }
    }
}