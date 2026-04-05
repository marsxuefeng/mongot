# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0.0] - 2026-04-05

### Added
- Initial project scaffold for MongoDB TUI client
- mongot-core library with connection management, query execution, and data browsing modules
- mongot CLI application entry point
- Complete documentation: PRD.md, ARCH.md, DATA_MODEL.md
- Workspace configuration with tokio, mongodb, ratatui dependencies

### Infrastructure
- Cargo workspace setup with mongot-core and mongot packages
- Error handling with custom ErrorCode enum
- Configuration storage with TOML support
- Query syntax highlighting and auto-completion foundations

### Modules
- **connection**: ConnectionConfig, ConnectionId, ConnectionOptions
- **explorer**: Database tree, collection metadata, stats
- **query**: QueryOptions, AggregateOptions, QueryResult, syntax highlighter
- **config**: ConfigStorage trait, TomlConfigStore, templates, history
- **result**: InsertResult, UpdateResult, DeleteResult, formatters