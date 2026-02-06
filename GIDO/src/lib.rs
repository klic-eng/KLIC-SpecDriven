//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod gido_paths;
pub mod mapping;
pub mod code_quality;

// Re-export commonly used types
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager, FunctionScanner};
pub use code_quality::{QualityMetric, TRUSTScore, MetricValue, QualityGrade, Rule, RuleRegistry, RuleChecker, RuleSeverity, RuleCategory, Violation};
