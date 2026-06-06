//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.

pub mod code_quality;
pub mod compliance;
pub mod gido_paths;
pub mod lacuna;
pub mod lex;
pub mod llm;
pub mod mapping;
pub mod requirement_ids;

// HADA 3단계 검토
pub mod hada_agents;
pub mod hada_types;
pub use hada_types::*;

// Planning 시스템
pub mod planning;

// MUSE 시스템
pub mod hooks;
pub mod muse;

// Sponte: 자율 실험 루프 엔진
pub mod sponte;

// Harness: scalar-loop invariant enforcement
pub mod harness;

// Discover: TIDE-based proactive spec cross-discovery
pub mod discover;

// Re-export commonly used types
pub use code_quality::{
    install_git_hooks, GitHook, QualitySnapshot, ScanInterval, ScheduleConfig, Scheduler,
    SchedulerError,
};
pub use code_quality::{
    FileQualitySummary, MappingQualityIntegrator, MappingQualityReport, SpecQualitySummary,
    UnmappedFileWithIssues,
};
pub use code_quality::{
    MetricValue, QualityGrade, QualityMetric, Rule, RuleCategory, RuleChecker, RuleRegistry,
    RuleSeverity, TRUSTScore, Violation,
};
pub use mapping::{FunctionScanner, MappingEntry, MappingFile, MappingManager, SpecMapping};
