//! MQL 解析器

use crate::Result;
use std::collections::HashSet;

/// MQL 关键字
pub const MQL_KEYWORDS: &[&str] = &[
    "db", "collection", "find", "findOne", "insertOne", "insertMany", "updateOne", "updateMany",
    "replaceOne", "deleteOne", "deleteMany", "count", "distinct", "aggregate", "explain",
    "filter", "projection", "sort", "limit", "skip", "batchSize", "hint", "comment",
    "maxTimeMS", "allowDiskUse", "returnNewDocument", "upsert", "multi",
    // 操作符
    "$eq", "$ne", "$gt", "$gte", "$lt", "$lte", "$in", "$nin", "$and", "$or", "$not", "$nor",
    "$exists", "$type", "$regex", "$text", "$where", "$all", "$elemMatch", "$size",
    "$set", "$unset", "$inc", "$mul", "$min", "$max", "$rename", "$currentDate",
    "$push", "$pull", "$addToSet", "$each", "$slice", "$sort", "$position",
    "$avg", "$sum", "$min", "$max", "$first", "$last", "$stdDevPop", "$stdDevSamp",
    "$group", "$match", "$project", "$sort", "$limit", "$skip", "$unwind", "$lookup",
    "$facet", "$bucket", "$bucketAuto", "$count", "$geoNear", "$graphLookup",
    // 聚合阶段
    "$addFields", "$collStats", "$count", "$facet", "$geoNear", "$graphLookup",
    "$group", "$indexStats", "$limit", "$listSessions", "$lookup", "$match", "$merge",
    "$out", "$project", "$redact", "$replaceRoot", "$replaceWith", "$sample", "$set",
    "$skip", "$sort", "$sortByCount", "$unset", "$unwind",
];

/// 聚合关键字
pub const AGGREGATE_KEYWORDS: &[&str] = &[
    "$group", "$match", "$project", "$sort", "$limit", "$skip", "$unwind", "$lookup",
    "$facet", "$bucket", "$bucketAuto", "$count", "$geoNear", "$graphLookup",
    "$addFields", "$collStats", "$indexStats", "$listSessions", "$merge", "$out",
    "$redact", "$replaceRoot", "$replaceWith", "$sample", "$set", "$sortByCount", "$unset",
];

/// 解析的查询
#[derive(Debug, Clone)]
pub struct ParsedQuery {
    pub query_type: crate::query::QueryType,
    pub database: Option<String>,
    pub collection: Option<String>,
    pub filter: Option<String>,
    pub projection: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub skip: Option<i64>,
    pub update: Option<String>,
    pub pipeline: Option<Vec<String>>,
    pub options: QueryParseOptions,
}

/// 查询解析选项
#[derive(Debug, Clone, Default)]
pub struct QueryParseOptions {
    pub validate_only: bool,
    pub preserve_whitespace: bool,
    pub batch_size: Option<i32>,
}

/// MQL 解析器
pub struct MqlParser {
    keywords: HashSet<&'static str>,
    aggregate_keywords: HashSet<&'static str>,
}

impl MqlParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        let keywords: HashSet<&'static str> = MQL_KEYWORDS.iter().cloned().collect();
        let aggregate_keywords: HashSet<&'static str> = AGGREGATE_KEYWORDS.iter().cloned().collect();

        Self {
            keywords,
            aggregate_keywords,
        }
    }

    /// 解析 MQL 字符串
    pub fn parse(&self, input: &str) -> Result<ParsedQuery> {
        let input = input.trim();

        // 检测是否是聚合管道
        if input.starts_with('[') || input.contains("$group") || input.contains("$match") {
            return self.parse_aggregate(input);
        }

        // 解析 db.collection.method(...) 格式
        self.parse_query(input)
    }

    /// 解析普通查询
    fn parse_query(&self, input: &str) -> Result<ParsedQuery> {
        // 简单解析: db.collection.find({...})
        let input = input.trim();

        // 检测查询类型
        let query_type = self.detect_query_type(input);

        let mut parsed = ParsedQuery {
            query_type,
            database: None,
            collection: None,
            filter: None,
            projection: None,
            sort: None,
            limit: None,
            skip: None,
            update: None,
            pipeline: None,
            options: QueryParseOptions::default(),
        };

        // 尝试提取 database.collection
        if let Some((db_coll, method_part)) = input.split_once('.') {
            let parts: Vec<&str> = db_coll.splitn(2, '.').collect();
            if parts.len() == 2 && parts[0] == "db" {
                parsed.database = Some(parts[1].to_string());
            }

            // 提取方法
            if let Some((method, args)) = method_part.find('(').map(|i| method_part.split_at(i)) {
                match method {
                    "find" | "findOne" => {
                        parsed.query_type = if method == "find" {
                            crate::query::QueryType::Find
                        } else {
                            crate::query::QueryType::FindOne
                        };
                        self.parse_find_args(args, &mut parsed)?;
                    }
                    "insertOne" | "insertMany" => {
                        parsed.query_type = if method == "insertOne" {
                            crate::query::QueryType::InsertOne
                        } else {
                            crate::query::QueryType::InsertMany
                        };
                    }
                    "updateOne" | "updateMany" | "replaceOne" => {
                        parsed.query_type = match method {
                            "updateOne" => crate::query::QueryType::UpdateOne,
                            "updateMany" => crate::query::QueryType::UpdateMany,
                            _ => crate::query::QueryType::ReplaceOne,
                        };
                        self.parse_update_args(args, &mut parsed)?;
                    }
                    "deleteOne" | "deleteMany" => {
                        parsed.query_type = if method == "deleteOne" {
                            crate::query::QueryType::DeleteOne
                        } else {
                            crate::query::QueryType::DeleteMany
                        };
                    }
                    "count" => {
                        parsed.query_type = crate::query::QueryType::Count;
                    }
                    "distinct" => {
                        parsed.query_type = crate::query::QueryType::Distinct;
                    }
                    "aggregate" => {
                        parsed.query_type = crate::query::QueryType::Aggregate;
                        self.parse_aggregate_args(args, &mut parsed)?;
                    }
                    _ => {}
                }
            }
        }

        Ok(parsed)
    }

    /// 解析 find/findOne 参数
    fn parse_find_args(&self, args: &str, parsed: &mut ParsedQuery) -> Result<()> {
        // 移除括号
        let args = args.trim_matches(|c| c == '(' || c == ')');

        // 简单解析：第一个参数是 filter，第二个是 options
        let parts: Vec<&str> = args.splitn(2, ',').collect();

        if let Some(filter) = parts.first() {
            if !filter.trim().is_empty() && filter.trim() != "{}" {
                parsed.filter = Some(filter.trim().to_string());
            }
        }

        if parts.len() > 1 {
            // 解析选项
            let options = parts[1].trim();
            self.parse_options(options, parsed)?;
        }

        Ok(())
    }

    /// 解析 update 参数
    fn parse_update_args(&self, args: &str, parsed: &mut ParsedQuery) -> Result<()> {
        let args = args.trim_matches(|c| c == '(' || c == ')');
        let parts: Vec<&str> = args.splitn(3, ',').collect();

        if let Some(filter) = parts.first() {
            if !filter.trim().is_empty() && filter.trim() != "{}" {
                parsed.filter = Some(filter.trim().to_string());
            }
        }

        if parts.len() > 1 {
            parsed.update = Some(parts[1].trim().to_string());
        }

        if parts.len() > 2 {
            let options = parts[2].trim();
            self.parse_options(options, parsed)?;
        }

        Ok(())
    }

    /// 解析 aggregate 参数
    fn parse_aggregate_args(&self, args: &str, parsed: &mut ParsedQuery) -> Result<()> {
        let args = args.trim_matches(|c| c == '(' || c == ')');
        parsed.pipeline = Some(vec![args.to_string()]);
        Ok(())
    }

    /// 解析选项对象
    fn parse_options(&self, options: &str, parsed: &mut ParsedQuery) -> Result<()> {
        // 简单的选项解析
        if options.contains("sort") {
            if let Some(start) = options.find("sort") {
                let rest = &options[start..];
                if let Some(end) = rest.find(|c: char| c == ',' || c == '}') {
                    parsed.sort = Some(rest[5..end].trim().to_string());
                }
            }
        }

        if options.contains("limit") {
            if let Some(start) = options.find("limit") {
                let rest = &options[start..];
                if let Some(end) = rest.find(|c: char| c == ',' || c == '}') {
                    let limit_str = rest[6..end].trim();
                    if let Ok(limit) = limit_str.parse::<i64>() {
                        parsed.limit = Some(limit);
                    }
                }
            }
        }

        if options.contains("skip") {
            if let Some(start) = options.find("skip") {
                let rest = &options[start..];
                if let Some(end) = rest.find(|c: char| c == ',' || c == '}') {
                    let skip_str = rest[5..end].trim();
                    if let Ok(skip) = skip_str.parse::<i64>() {
                        parsed.skip = Some(skip);
                    }
                }
            }
        }

        Ok(())
    }

    /// 解析聚合管道
    fn parse_aggregate(&self, input: &str) -> Result<ParsedQuery> {
        // 简单解析：提取 JSON 数组
        let pipeline_str = input.trim().trim_start_matches("db.").trim_start_matches(".aggregate(");
        let pipeline_str = pipeline_str.trim_matches(|c| c == '(' || c == ')');

        let pipeline: Vec<String> = vec![pipeline_str.to_string()];

        Ok(ParsedQuery {
            query_type: crate::query::QueryType::Aggregate,
            database: None,
            collection: None,
            filter: None,
            projection: None,
            sort: None,
            limit: None,
            skip: None,
            update: None,
            pipeline: Some(pipeline),
            options: QueryParseOptions::default(),
        })
    }

    /// 检测查询类型
    fn detect_query_type(&self, input: &str) -> crate::query::QueryType {
        let input_lower = input.to_lowercase();

        if input_lower.contains(".findone(") {
            crate::query::QueryType::FindOne
        } else if input_lower.contains(".find(") {
            crate::query::QueryType::Find
        } else if input_lower.contains(".insertone(") {
            crate::query::QueryType::InsertOne
        } else if input_lower.contains(".insertmany(") {
            crate::query::QueryType::InsertMany
        } else if input_lower.contains(".updateone(") {
            crate::query::QueryType::UpdateOne
        } else if input_lower.contains(".updatemany(") {
            crate::query::QueryType::UpdateMany
        } else if input_lower.contains(".replaceone(") {
            crate::query::QueryType::ReplaceOne
        } else if input_lower.contains(".deleteone(") {
            crate::query::QueryType::DeleteOne
        } else if input_lower.contains(".deletemany(") {
            crate::query::QueryType::DeleteMany
        } else if input_lower.contains(".count(") {
            crate::query::QueryType::Count
        } else if input_lower.contains(".distinct(") {
            crate::query::QueryType::Distinct
        } else if input_lower.contains(".aggregate(") {
            crate::query::QueryType::Aggregate
        } else if input_lower.contains(".explain(") {
            crate::query::QueryType::Explain
        } else {
            crate::query::QueryType::Unknown
        }
    }

    /// 验证语法
    pub fn validate(&self, input: &str) -> ValidationResult {
        let mut errors = Vec::new();

        // 基本语法检查
        let input = input.trim();

        if input.is_empty() {
            errors.push(ValidationError {
                message: "Query cannot be empty".to_string(),
                position: None,
            });
            return ValidationResult {
                valid: false,
                errors,
            };
        }

        // 检查括号匹配
        let mut paren_depth = 0;
        for (i, c) in input.char_indices() {
            match c {
                '(' | '[' | '{' => paren_depth += 1,
                ')' | ']' | '}' => {
                    paren_depth -= 1;
                    if paren_depth < 0 {
                        errors.push(ValidationError {
                            message: "Unmatched closing bracket".to_string(),
                            position: Some(i),
                        });
                    }
                }
                _ => {}
            }
        }

        if paren_depth > 0 {
            errors.push(ValidationError {
                message: "Unmatched opening bracket".to_string(),
                position: None,
            });
        }

        ValidationResult {
            valid: errors.is_empty(),
            errors,
        }
    }
}

impl Default for MqlParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 验证结果
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
}

/// 验证错误
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub message: String,
    pub position: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::QueryType;

    #[test]
    fn test_detect_query_type() {
        let parser = MqlParser::new();

        assert_eq!(parser.detect_query_type("db.users.find({})"), QueryType::Find);
        assert_eq!(parser.detect_query_type("db.users.findOne({})"), QueryType::FindOne);
        assert_eq!(parser.detect_query_type("db.users.insertOne({})"), QueryType::InsertOne);
    }

    #[test]
    fn test_validate() {
        let parser = MqlParser::new();

        let result = parser.validate("db.users.find({})");
        assert!(result.valid);

        let result = parser.validate("db.users.find({");
        assert!(!result.valid);
    }
}