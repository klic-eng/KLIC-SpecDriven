//! Error Knowledge Base Module
//!
//! Tracks errors and their solutions for learning and resilience

pub mod classifier;
pub mod resolver;
pub mod search;
pub mod store;
pub mod types;

pub use classifier::{ClassifyResult, ErrorClassifier};
pub use resolver::ErrorResolver;
pub use search::{ErrorDbSearch, SuggestResult};
pub use store::{ErrorDbStore, ErrorStats};
pub use types::{ErrorEntry, ErrorSolution};
