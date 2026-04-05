//! 自动补全

use serde::{Deserialize, Serialize};

/// 补全项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Completion {
    pub text: String,
    pub display_text: String,
    pub completion_type: CompletionType,
    pub start: usize,
    pub end: usize,
    pub priority: i32,
}

/// 补全类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompletionType {
    Keyword,
    Collection,
    Field,
    Function,
    Template,
    History,
}

/// 自动补全引擎
pub struct Autocompleter;

impl Autocompleter {
    /// 获取补全建议
    pub fn get_suggestions(input: &str, _cursor_pos: usize) -> Vec<Completion> {
        let mut suggestions = Vec::new();

        // 获取当前单词
        let current_word = input.split_whitespace().last().unwrap_or("");

        if current_word.is_empty() {
            return suggestions;
        }

        // 关键字补全
        for kw in super::highlighter::MQL_KEYWORDS {
            if kw.to_lowercase().starts_with(&current_word.to_lowercase()) {
                suggestions.push(Completion {
                    text: kw.to_string(),
                    display_text: format!("{} (keyword)", kw),
                    completion_type: CompletionType::Keyword,
                    start: input.len() - current_word.len(),
                    end: input.len(),
                    priority: 100,
                });
            }
        }

        // 聚合阶段补全
        for stage in super::highlighter::AGGREGATE_STAGES {
            if stage.to_lowercase().starts_with(&current_word.to_lowercase()) {
                suggestions.push(Completion {
                    text: stage.to_string(),
                    display_text: format!("{} (aggregation stage)", stage),
                    completion_type: CompletionType::Function,
                    start: input.len() - current_word.len(),
                    end: input.len(),
                    priority: 90,
                });
            }
        }

        // BSON 对象补全
        for obj in super::highlighter::BSON_OBJECTS {
            if obj.to_lowercase().starts_with(&current_word.to_lowercase()) {
                suggestions.push(Completion {
                    text: format!("{}(", obj),
                    display_text: format!("{} (BSON object)", obj),
                    completion_type: CompletionType::Object,
                    start: input.len() - current_word.len(),
                    end: input.len(),
                    priority: 80,
                });
            }
        }

        // 按优先级排序
        suggestions.sort_by(|a, b| b.priority.cmp(&a.priority));

        // 限制返回数量
        suggestions.truncate(20);

        suggestions
    }
}