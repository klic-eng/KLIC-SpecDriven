// src/code_quality/mod.rs
pub mod gates;
pub mod integration;
pub mod metrics;
pub mod rules;
pub mod scheduler;

pub use gates::{FailedCheck, GateConfig, GateResult, QualityGate, ViolationCounts};
pub use integration::{
    FileQualitySummary, MappingQualityIntegrator, MappingQualityReport, SpecQualitySummary,
    UnmappedFileWithIssues,
};
pub use metrics::{MetricValue, QualityGrade, QualityMetric, TRUSTScore};
pub use rules::{Rule, RuleCategory, RuleChecker, RuleRegistry, RuleSeverity, Violation};
pub use scheduler::{
    install_git_hooks, GitHook, QualitySnapshot, ScanInterval, ScheduleConfig, Scheduler,
    SchedulerError,
};
