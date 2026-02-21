//! Hook Infrastructure Module
//!
//! Claude Code 호환 이벤트 후킹 시스템

pub mod matcher;
pub mod registry;
pub mod runner;
pub mod script;
pub mod types;

// Re-exports added after types are implemented
pub use runner::{HookResult, HookRunner};
pub use script::{ScriptExecutor, ScriptResult};
pub use types::{Hook, HookEvent, Matcher};
