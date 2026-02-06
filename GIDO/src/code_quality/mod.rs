// src/code_quality/mod.rs
pub mod metrics;
pub mod rules;
pub mod gates;
pub mod integration;
pub mod scheduler;

pub use metrics::{QualityMetric, TRUSTScore, MetricValue, QualityGrade};
pub use rules::{Rule, RuleRegistry, RuleChecker, RuleSeverity, RuleCategory, Violation};
pub use gates::{QualityGate, GateConfig, GateResult, ViolationCounts, FailedCheck};
pub use integration::{
    MappingQualityIntegrator, MappingQualityReport, SpecQualitySummary,
    FileQualitySummary, UnmappedFileWithIssues
};
pub use scheduler::{Scheduler, ScanInterval, QualitySnapshot, ScheduleConfig, SchedulerError, GitHook, install_git_hooks};
