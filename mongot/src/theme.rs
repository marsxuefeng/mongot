//! 主题系统 - 支持浅色/深色模式，跟随系统偏好

use ratatui::style::Color;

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

/// 主题定义
#[derive(Debug, Clone)]
pub struct Theme {
    pub mode: ThemeMode,

    // 基础颜色
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub bg_tertiary: Color,
    pub fg_primary: Color,
    pub fg_secondary: Color,
    pub fg_muted: Color,

    // 强调色
    pub accent: Color,
    pub accent_bold: Color,

    // 功能色
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub info: Color,

    // 语法高亮
    pub syntax_keyword: Color,
    pub syntax_string: Color,
    pub syntax_number: Color,
    pub syntax_comment: Color,
    pub syntax_object: Color,
    pub syntax_operator: Color,
}

impl Theme {
    /// 创建深色主题
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,

            // 深色主题配色
            bg_primary: Color::Black,
            bg_secondary: Color::DarkGray,
            bg_tertiary: Color::Rgb(30, 30, 30),
            fg_primary: Color::White,
            fg_secondary: Color::Gray,
            fg_muted: Color::DarkGray,

            // 强调色 - MongoDB 绿色系
            accent: Color::LightGreen,
            accent_bold: Color::Green,

            // 功能色
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::LightCyan,

            // 语法高亮
            syntax_keyword: Color::LightCyan,
            syntax_string: Color::LightGreen,
            syntax_number: Color::LightMagenta,
            syntax_comment: Color::DarkGray,
            syntax_object: Color::LightYellow,
            syntax_operator: Color::Yellow,
        }
    }

    /// 创建浅色主题
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,

            // 浅色主题配色
            bg_primary: Color::White,
            bg_secondary: Color::Rgb(240, 240, 240),
            bg_tertiary: Color::Rgb(230, 230, 230),
            fg_primary: Color::Black,
            fg_secondary: Color::DarkGray,
            fg_muted: Color::Gray,

            // 强调色 - MongoDB 绿色系 (深色版本，更适合浅色背景)
            accent: Color::Green,
            accent_bold: Color::Rgb(0, 100, 0), // dark green

            // 功能色
            success: Color::Rgb(0, 100, 0), // dark green
            warning: Color::Yellow,
            error: Color::Red,
            info: Color::Blue,

            // 语法高亮 (深色版本)
            syntax_keyword: Color::Blue,
            syntax_string: Color::Rgb(0, 100, 0),   // dark green
            syntax_number: Color::Magenta,
            syntax_comment: Color::Gray,
            syntax_object: Color::Rgb(180, 130, 0), // dark yellow
            syntax_operator: Color::Black,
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