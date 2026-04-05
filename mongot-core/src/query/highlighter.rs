//! 语法高亮

use serde::{Deserialize, Serialize};

/// 高亮片段
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightedSpan {
    pub start: usize,
    pub end: usize,
    pub style: HighlightStyle,
}

/// 高亮样式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HighlightStyle {
    Keyword,
    String,
    Number,
    Comment,
    Operator,
    Variable,
    Function,
    Object,
    Property,
    Error,
    #[default]
    Plain,
}

/// MQL 关键字
pub const MQL_KEYWORDS: &[&str] = &[
    "db", "collection", "find", "findOne", "insertOne", "insertMany",
    "updateOne", "updateMany", "replaceOne", "deleteOne", "deleteMany",
    "aggregate", "count", "distinct", "createIndex", "dropIndex",
    "create", "drop", "renameCollection",
    "true", "false", "null", "undefined",
    "return", "var", "let", "const", "function",
];

/// MQL 聚合阶段
pub const AGGREGATE_STAGES: &[&str] = &[
    "$match", "$project", "$group", "$sort", "$limit", "$skip",
    "$unwind", "$lookup", "$facet", "$bucket", "$bucketAuto",
    "$count", "$addFields", "$set", "$unset", "$replaceRoot",
    "$merge", "$out", "$geoNear",
];

/// MongoDB 对象
pub const BSON_OBJECTS: &[&str] = &[
    "ObjectId", "ISODate", "Timestamp", "NumberLong", "NumberInt",
    "NumberDecimal", "BinData", "HexData", "UUID", "DBRef",
    "MinKey", "MaxKey", "RegExp",
];

/// 语法高亮生成器
pub struct SyntaxHighlighter;

impl SyntaxHighlighter {
    /// 生成高亮片段
    pub fn highlight(input: &str) -> Vec<HighlightedSpan> {
        let mut spans = Vec::new();
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            // 跳过空白
            if chars[i].is_whitespace() {
                i += 1;
                continue;
            }

            let remaining = &input[i..];
            let start = i;

            // 注释
            if remaining.starts_with("//") {
                let end = input.find('\n').map(|p| i + p).unwrap_or(chars.len());
                spans.push(HighlightedSpan { start, end, style: HighlightStyle::Comment });
                i = end;
                continue;
            }

            // 多行注释
            if remaining.starts_with("/*") {
                if let Some(end) = input[i..].find("*/") {
                    spans.push(HighlightedSpan { start, end: i + end + 2, style: HighlightStyle::Comment });
                    i += end + 2;
                } else {
                    spans.push(HighlightedSpan { start, end: chars.len(), style: HighlightStyle::Comment });
                    break;
                }
                continue;
            }

            // 字符串
            if chars[i] == '"' || chars[i] == '\'' {
                let quote = chars[i];
                let mut j = i + 1;
                while j < chars.len() && (chars[j] != quote || chars[j.saturating_sub(1)] == '\\') {
                    j += 1;
                }
                spans.push(HighlightedSpan { start, end: j + 1, style: HighlightStyle::String });
                i = j + 1;
                continue;
            }

            // 数字
            if chars[i].is_ascii_digit() || (chars[i] == '.' && chars.get(i + 1).map(|c| c.is_ascii_digit()).unwrap_or(false)) {
                let mut j = i;
                while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.' || chars[j] == 'e' || chars[j] == 'E' || chars[j] == '-' && j > i) {
                    j += 1;
                }
                spans.push(HighlightedSpan { start, end: j, style: HighlightStyle::Number });
                i = j;
                continue;
            }

            // 标识符/关键字
            if chars[i].is_alphabetic() || chars[i] == '_' {
                let mut j = i;
                while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                let word = &input[i..j];

                // 检查关键字
                if MQL_KEYWORDS.contains(&word) || AGGREGATE_STAGES.iter().any(|s| word == *s) {
                    spans.push(HighlightedSpan { start, end: j, style: HighlightStyle::Keyword });
                } else if BSON_OBJECTS.iter().any(|s| word == *s) || word.starts_with('$') {
                    spans.push(HighlightedSpan { start, end: j, style: HighlightStyle::Object });
                } else if word.ends_with("()") {
                    spans.push(HighlightedSpan { start, end: j, style: HighlightStyle::Function });
                } else {
                    i = j;
                    continue;
                }
                i = j;
                continue;
            }

            i += 1;
        }

        spans
    }
}