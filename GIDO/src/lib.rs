//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod mapping;

// Re-export commonly used types
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager, FunctionScanner};
