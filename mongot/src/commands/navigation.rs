//! 导航相关命令

use crate::app::{AppState, FocusArea, Tab};
use mongot_core::explorer::TreeNodeId;
use std::sync::Arc;

/// 导航命令结果
pub type NavigationResult<T> = std::result::Result<T, String>;

/// 切换侧边栏显示
pub fn toggle_sidebar(state: &Arc<AppState>) -> NavigationResult<()> {
    // TODO: 实现侧边栏切换
    tracing::info!("Toggle sidebar");
    Ok(())
}

/// 切换到下一个焦点区域
pub fn next_focus(state: &Arc<AppState>) -> NavigationResult<FocusArea> {
    let mut focus = state.ui.focus.write().map_err(|e| e.to_string())?;
    *focus = match *focus {
        FocusArea::Sidebar => FocusArea::Editor,
        FocusArea::Editor => FocusArea::Result,
        FocusArea::Result => FocusArea::Status,
        FocusArea::Status => FocusArea::Sidebar,
    };
    Ok(*focus)
}

/// 切换到上一个焦点区域
pub fn prev_focus(state: &Arc<AppState>) -> NavigationResult<FocusArea> {
    let mut focus = state.ui.focus.write().map_err(|e| e.to_string())?;
    *focus = match *focus {
        FocusArea::Sidebar => FocusArea::Status,
        FocusArea::Editor => FocusArea::Sidebar,
        FocusArea::Result => FocusArea::Editor,
        FocusArea::Status => FocusArea::Result,
    };
    Ok(*focus)
}

/// 导航到上一个节点
pub fn navigate_up(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut selected = state.navigation.selected_path.write().map_err(|e| e.to_string())?;
    if !selected.is_empty() {
        selected.pop();
    }
    Ok(())
}

/// 导航到下一个节点
pub fn navigate_down(state: &Arc<AppState>) -> NavigationResult<()> {
    // 获取当前选中节点的子节点
    tracing::info!("Navigate down");
    Ok(())
}

/// 展开节点
pub fn expand_node(state: &Arc<AppState>, node_id: TreeNodeId) -> NavigationResult<()> {
    let mut expanded = state.navigation.expanded_nodes.write().map_err(|e| e.to_string())?;
    expanded.push(node_id);
    Ok(())
}

/// 折叠节点
pub fn collapse_node(state: &Arc<AppState>, node_id: TreeNodeId) -> NavigationResult<()> {
    let mut expanded = state.navigation.expanded_nodes.write().map_err(|e| e.to_string())?;
    expanded.retain(|id| id != &node_id);
    Ok(())
}

/// 切换节点展开状态
pub fn toggle_node(state: &Arc<AppState>, node_id: TreeNodeId) -> NavigationResult<()> {
    let mut expanded = state.navigation.expanded_nodes.write().map_err(|e| e.to_string())?;
    if let Some(pos) = expanded.iter().position(|id| id == &node_id) {
        expanded.remove(pos);
    } else {
        expanded.push(node_id);
    }
    Ok(())
}

/// 切换标签页
pub fn switch_tab(state: &Arc<AppState>, tab: Tab) -> NavigationResult<()> {
    let mut active_tab = state.ui.active_tab.write().map_err(|e| e.to_string())?;
    *active_tab = tab;
    Ok(())
}

/// 显示帮助面板
pub fn show_help(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut show_help = state.ui.show_help.write().map_err(|e| e.to_string())?;
    *show_help = true;
    Ok(())
}

/// 隐藏帮助面板
pub fn hide_help(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut show_help = state.ui.show_help.write().map_err(|e| e.to_string())?;
    *show_help = false;
    Ok(())
}

/// 切换帮助面板
pub fn toggle_help(state: &Arc<AppState>) -> NavigationResult<bool> {
    let mut show_help = state.ui.show_help.write().map_err(|e| e.to_string())?;
    *show_help = !*show_help;
    Ok(*show_help)
}

/// 显示命令面板
pub fn show_command_palette(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut show = state.ui.show_command_palette.write().map_err(|e| e.to_string())?;
    *show = true;
    Ok(())
}

/// 隐藏命令面板
pub fn hide_command_palette(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut show = state.ui.show_command_palette.write().map_err(|e| e.to_string())?;
    *show = false;
    Ok(())
}

/// 切换命令面板
pub fn toggle_command_palette(state: &Arc<AppState>) -> NavigationResult<bool> {
    let mut show = state.ui.show_command_palette.write().map_err(|e| e.to_string())?;
    *show = !*show;
    Ok(*show)
}

/// 关闭模态对话框
pub fn close_modal(state: &Arc<AppState>) -> NavigationResult<()> {
    let mut modal = state.ui.modal.write().map_err(|e| e.to_string())?;
    *modal = None;
    Ok(())
}