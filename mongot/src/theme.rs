//! 主题系统 - 支持浅色/深色模式，跟随系统偏好

use ratatui::style::{Color, Modifier};
use ratatui::widgets::BorderType;

/// 主题模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

/// 检测系统主题偏好
pub fn detect_system_theme() -> ThemeMode {
    // 检查环境变量 (macOS Ventura+)
    // COLOR_SCHEME_LIGHT 或 COLOR_SCHEME_DARK
    if let Ok(color_scheme) = std::env::var("COLOR_SCHEME_LIGHT") {
        if color_scheme == "1" {
            return ThemeMode::Light;
        }
    }

    // 检查终端背景色 heuristic
    // 读取 TERM_PROGRAM 和 COLORFGBG
    if let Ok(color_fg_bg) = std::env::var("COLORFGBG") {
        // COLORFGBG 格式: "15;0" (前景;背景)
        // 背景 0-7 是深色, 8-15 是浅色
        if let Some(bg) = color_fg_bg.split(';').nth(1) {
            if let Ok(bg_num) = bg.parse::<i32>() {
                if bg_num >= 8 {
                    return ThemeMode::Light;
                }
            }
        }
    }

    // 默认使用深色主题
    ThemeMode::Dark
}

/// 主题定义 - 专业级UI配色
#[derive(Debug, Clone)]
pub struct Theme {
    pub mode: ThemeMode,

    // ========== 基础颜色 ==========
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub bg_tertiary: Color,
    pub fg_primary: Color,
    pub fg_secondary: Color,
    pub fg_muted: Color,

    // ========== 强调色 ==========
    pub accent: Color,
    pub accent_bold: Color,

    // ========== 功能色 ==========
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,

    // ========== 语法高亮 ==========
    pub syntax_keyword: Color,
    pub syntax_string: Color,
    pub syntax_number: Color,
    pub syntax_comment: Color,
    pub syntax_object: Color,
    pub syntax_operator: Color,

    // ========== 边框样式 ==========
    pub border: Color,
    pub border_focused: Color,
    pub border_type: BorderType,

    // ========== 选中状态 ==========
    pub selection_bg: Color,
    pub selection_fg: Color,
    pub highlight_bg: Color,
    pub highlight_fg: Color,

    // ========== 滚动条 ==========
    pub scrollbar_thumb: Color,
    pub scrollbar_track: Color,

    // ========== 标题样式 ==========
    pub title_fg: Color,
    pub title_modifier: Modifier,
}

impl Theme {
    /// 创建深色主题 - 专业级深色UI
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,

            // 深色主题配色 - 更柔和的深灰
            bg_primary: Color::Rgb(10, 10, 12),      // 接近纯黑，微暖
            bg_secondary: Color::Rgb(30, 32, 38),    // 深灰蓝
            bg_tertiary: Color::Rgb(40, 44, 52),     // 中灰
            fg_primary: Color::Rgb(220, 220, 225),   // 柔和白
            fg_secondary: Color::Rgb(160, 165, 175), // 浅灰
            fg_muted: Color::Rgb(90, 95, 105),       // 暗灰

            // 强调色 - MongoDB 品牌绿色系 (更专业)
            accent: Color::Rgb(86, 198, 64),         // MongoDB 绿
            accent_bold: Color::Rgb(60, 165, 45),    // 深绿

            // 功能色
            success: Color::Rgb(86, 198, 64),        // MongoDB 绿
            warning: Color::Rgb(255, 204, 0),        // 柔和黄
            error: Color::Rgb(255, 85, 85),          // 柔和红
            info: Color::Rgb(65, 166, 246),          // 柔和蓝

            // 语法高亮
            syntax_keyword: Color::Rgb(86, 198, 64), // MongoDB 绿
            syntax_string: Color::Rgb(255, 200, 85), // 暖黄
            syntax_number: Color::Rgb(255, 136, 236),// 粉色
            syntax_comment: Color::Rgb(90, 95, 105), // 暗灰
            syntax_object: Color::Rgb(255, 204, 0),  // 黄色
            syntax_operator: Color::Rgb(220, 220, 225), // 白色

            // 边框样式
            border: Color::Rgb(60, 65, 75),
            border_focused: Color::Rgb(86, 198, 64), // 聚焦时用强调色
            border_type: BorderType::Rounded,

            // 选中状态
            selection_bg: Color::Rgb(50, 56, 66),
            selection_fg: Color::Rgb(220, 220, 225),
            highlight_bg: Color::Rgb(40, 44, 52),
            highlight_fg: Color::Rgb(86, 198, 64),

            // 滚动条
            scrollbar_thumb: Color::Rgb(70, 75, 85),
            scrollbar_track: Color::Rgb(25, 27, 32),

            // 标题样式
            title_fg: Color::Rgb(220, 220, 225),
            title_modifier: Modifier::BOLD,
        }
    }

    /// 创建浅色主题 - 专业级浅色UI
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,

            // 浅色主题配色 - 柔和护眼
            bg_primary: Color::White,
            bg_secondary: Color::Rgb(248, 249, 251),
            bg_tertiary: Color::Rgb(233, 236, 241),
            fg_primary: Color::Rgb(33, 37, 41),
            fg_secondary: Color::Rgb(110, 116, 124),
            fg_muted: Color::Rgb(173, 181, 189),

            // 强调色 - MongoDB 绿色系 (深色版本)
            accent: Color::Rgb(60, 165, 45),
            accent_bold: Color::Rgb(45, 125, 35),

            // 功能色
            success: Color::Rgb(45, 125, 35),
            warning: Color::Rgb(200, 160, 0),
            error: Color::Rgb(220, 53, 69),
            info: Color::Rgb(32, 117, 209),

            // 语法高亮 (深色版本，更醒目)
            syntax_keyword: Color::Rgb(45, 125, 35),  // 深绿
            syntax_string: Color::Rgb(180, 100, 20),  // 棕色
            syntax_number: Color::Rgb(180, 40, 140),  // 紫红
            syntax_comment: Color::Rgb(173, 181, 189), // 浅灰
            syntax_object: Color::Rgb(180, 140, 0),   // 深黄
            syntax_operator: Color::Rgb(33, 37, 41),  // 近黑

            // 边框样式
            border: Color::Rgb(222, 226, 230),
            border_focused: Color::Rgb(60, 165, 45),
            border_type: BorderType::Rounded,

            // 选中状态
            selection_bg: Color::Rgb(233, 236, 241),
            selection_fg: Color::Rgb(33, 37, 41),
            highlight_bg: Color::Rgb(222, 226, 230),
            highlight_fg: Color::Rgb(60, 165, 45),

            // 滚动条
            scrollbar_thumb: Color::Rgb(180, 185, 192),
            scrollbar_track: Color::Rgb(245, 246, 248),

            // 标题样式
            title_fg: Color::Rgb(33, 37, 41),
            title_modifier: Modifier::BOLD,
        }
    }

    /// 根据模式创建主题
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    /// 检测并创建主题
    pub fn detect() -> Self {
        let mode = detect_system_theme();
        Self::from_mode(mode)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::detect()
    }
}