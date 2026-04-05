//! mongot-core - MongoDB TUI 客户端核心库
//!
//! 提供 MongoDB 连接管理、查询执行、数据浏览等核心功能。

pub mod error;
pub mod client;
pub mod connection;
pub mod explorer;
pub mod query;
pub mod config;
pub mod result;

pub use error::{Error, Result};
pub use client::MongoClient;