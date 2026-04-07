//! 查询相关命令

use crate::app::{AppState, ResultState, ViewMode};
use mongot_core::query::{MqlParser, QueryOptions, QueryResult};
use std::sync::Arc;

/// 查询执行结果
pub type QueryCommandResult<T> = std::result::Result<T, String>;

/// 执行查询
pub async fn execute_query(
    state: &Arc<AppState>,
    query: String,
    options: QueryOptions,
) -> QueryCommandResult<QueryResult> {
    // 验证查询语法
    let parser = MqlParser::new();
    let validation = parser.validate(&query);

    if !validation.valid {
        let error_messages: Vec<String> = validation.errors.iter().map(|e| e.message.clone()).collect();
        return Err(format!("Query validation failed: {}", error_messages.join(", ")));
    }

    // 解析查询
    let parsed = parser.parse(&query).map_err(|e| e.message.clone())?;

    // 获取活动连接
    let active_id = {
        let active = state.connection.active.read().map_err(|e| e.to_string())?;
        active.clone()
    };

    let active_id = active_id.ok_or("No active connection")?;

    // 从连接管理器获取连接
    let manager_guard = state.connection.manager.read().map_err(|e| e.to_string())?;
    let manager = manager_guard.as_ref().ok_or("Connection manager not initialized")?;

    let connection = manager.get_connection(&active_id).map_err(|e| e.message.clone())?;

    // 执行查询
    let start_time = std::time::Instant::now();

    let result = connection.execute(&query, options).map_err(|e| e.message.clone())?;

    let execution_time = start_time.elapsed().as_millis() as u64;

    // 更新结果状态
    let mut result_state = state.result;
    if let Ok(mut docs) = result_state.documents.write() {
        *docs = result.documents.clone();
    }
    if let Ok(mut stats) = result_state.stats.write() {
        stats.execution_time_ms = execution_time;
        stats.documents_returned = result.documents.len() as i64;
    }

    Ok(result)
}

/// 解释查询
pub async fn explain_query(state: &Arc<AppState>, query: String) -> QueryCommandResult<String> {
    let parser = MqlParser::new();
    let parsed = parser.parse(&query).map_err(|e| e.message.clone())?;

    Ok(format!("{:#?}", parsed))
}

/// 取消查询
pub fn cancel_query(_state: &Arc<AppState>) -> QueryCommandResult<()> {
    // TODO: 实现查询取消功能
    Ok(())
}

/// 切换视图模式
pub fn toggle_view_mode(state: &Arc<AppState>) -> QueryCommandResult<ViewMode> {
    let mut view_mode = state.result.view_mode.write().map_err(|e| e.to_string())?;
    *view_mode = match *view_mode {
        ViewMode::Table => ViewMode::Json,
        ViewMode::Json => ViewMode::Tree,
        ViewMode::Tree => ViewMode::Table,
    };
    Ok(*view_mode)
}

/// 切换到表格视图
pub fn view_table(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut view_mode = state.result.view_mode.write().map_err(|e| e.to_string())?;
    *view_mode = ViewMode::Table;
    Ok(())
}

/// 切换到 JSON 视图
pub fn view_json(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut view_mode = state.result.view_mode.write().map_err(|e| e.to_string())?;
    *view_mode = ViewMode::Json;
    Ok(())
}

/// 切换到树视图
pub fn view_tree(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut view_mode = state.result.view_mode.write().map_err(|e| e.to_string())?;
    *view_mode = ViewMode::Tree;
    Ok(())
}

/// 清除编辑器
pub fn clear_editor(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut content = state.editor.content.write().map_err(|e| e.to_string())?;
    *content = String::new();
    Ok(())
}

/// 撤销编辑
pub fn undo_edit(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut undo_stack = state.editor.undo_stack.write().map_err(|e| e.to_string())?;
    let mut redo_stack = state.editor.redo_stack.write().map_err(|e| e.to_string())?;
    let mut content = state.editor.content.write().map_err(|e| e.to_string())?;

    if let Some(prev_content) = undo_stack.pop() {
        redo_stack.push(content.clone());
        *content = prev_content;
    }

    Ok(())
}

/// 重做编辑
pub fn redo_edit(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut undo_stack = state.editor.undo_stack.write().map_err(|e| e.to_string())?;
    let mut redo_stack = state.editor.redo_stack.write().map_err(|e| e.to_string())?;
    let mut content = state.editor.content.write().map_err(|e| e.to_string())?;

    if let Some(next_content) = redo_stack.pop() {
        undo_stack.push(content.clone());
        *content = next_content;
    }

    Ok(())
}

/// 翻到下一页
pub fn next_page(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut pagination = state.result.pagination.write().map_err(|e| e.to_string())?;
    pagination.current_page += 1;
    Ok(())
}

/// 翻到上一页
pub fn prev_page(state: &Arc<AppState>) -> QueryCommandResult<()> {
    let mut pagination = state.result.pagination.write().map_err(|e| e.to_string())?;
    if pagination.current_page > 0 {
        pagination.current_page -= 1;
    }
    Ok(())
}