//! 查询引擎模块

pub mod executor;
pub mod highlighter;
pub mod autocomplete;
pub mod parser;

pub use executor::*;
pub use highlighter::*;
pub use autocomplete::*;
pub use parser::*;

// Re-export QueryType from executor
pub use executor::QueryType;

/// Result type for query operations
pub type Result<T> = crate::error::Result<T>;