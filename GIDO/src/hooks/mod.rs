//! Hook Infrastructure Module
//!
//! Claude Code 호환 이벤트 후킹 시스템

pub mod types;
pub mod registry;
pub mod matcher;
pub mod runner;
pub mod script;

// Re-exports added after types are implemented
pub use types::{HookEvent, Hook, Matcher};
pub use runner::{HookRunner, HookResult};
pub use script::{ScriptExecutor, ScriptResult};

