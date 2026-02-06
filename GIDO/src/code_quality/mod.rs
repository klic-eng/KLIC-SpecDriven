// src/code_quality/mod.rs
pub mod metrics;
pub mod rules;
pub mod gates;

pub use metrics::{QualityMetric, TRUSTScore, MetricValue, QualityGrade};
pub use rules::{Rule, RuleRegistry, RuleChecker, RuleSeverity, RuleCategory, Violation};
pub use gates::{QualityGate, GateConfig, GateResult, ViolationCounts, FailedCheck};
