//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod gido_paths;
pub mod mapping;
pub mod code_quality;
pub mod compliance;
pub mod llm;
pub mod requirement_ids;

// HADA 3단계 검토
pub mod hada_types;
pub mod hada_agents;
pub use hada_types::*;

// MUSE 시스템
pub mod muse;
pub mod hooks;

// Re-export commonly used types
pub use mapping::{SpecMapping, MappingFile, MappingEntry, MappingManager, FunctionScanner};
pub use code_quality::{QualityMetric, TRUSTScore, MetricValue, QualityGrade, Rule, RuleRegistry, RuleChecker, RuleSeverity, RuleCategory, Violation};
pub use code_quality::{MappingQualityIntegrator, MappingQualityReport, SpecQualitySummary, FileQualitySummary, UnmappedFileWithIssues};
pub use code_quality::{Scheduler, ScanInterval, QualitySnapshot, ScheduleConfig, SchedulerError, GitHook, install_git_hooks};
