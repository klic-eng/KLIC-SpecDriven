//! Self-Correction Engine
//!
//! Main engine for validating proposals and generating instructive feedback

use super::feedback::InstructiveFeedback;
use super::rules::{ValidationContext, ValidationResult, ValidationRule};
use std::sync::Arc;

/// Self-correction engine
pub struct SelfCorrectionEngine {
    rules: Vec<Arc<dyn ValidationRule>>,
}

impl SelfCorrectionEngine {
    /// Create new engine with default rules
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Create engine with GIDO constitution rules
    pub fn with_gido_rules() -> Self {
        use super::rules::{SpecRule, TddRule};

        let mut engine = Self::new();
        engine.register_rule(Arc::new(TddRule));
        engine.register_rule(Arc::new(SpecRule));
        engine
    }

    /// Register a validation rule
    pub fn register_rule(&mut self, rule: Arc<dyn ValidationRule>) {
        self.rules.push(rule);
    }

    /// Validate context against all rules
    pub fn validate(&self, context: &ValidationContext) -> Vec<ValidationResult> {
        self.rules
            .iter()
            .map(|rule| rule.validate(context))
            .collect()
    }

    /// Get all feedback from validation
    pub fn get_feedback(&self, context: &ValidationContext) -> Vec<InstructiveFeedback> {
        self.validate(context)
            .into_iter()
            .filter_map(|result| result.feedback)
            .collect()
    }

    /// Check if there are any blocking issues
    pub fn has_blocking_issues(&self, context: &ValidationContext) -> bool {
        self.validate(context)
            .iter()
            .any(|result| !result.passed && result.severity.is_blocking())
    }

    /// Format all feedback for display
    pub fn format_feedback(&self, context: &ValidationContext) -> String {
        let feedbacks = self.get_feedback(context);

        if feedbacks.is_empty() {
            "✅ All validations passed".to_string()
        } else {
            feedbacks
                .iter()
                .map(|f| f.format())
                .collect::<Vec<_>>()
                .join("\n---\n")
        }
    }

    /// Get summary of validation results
    pub fn summary(&self, context: &ValidationContext) -> ValidationSummary {
        let results = self.validate(context);

        let passed = results.iter().filter(|r| r.passed).count();
        let failed = results.iter().filter(|r| !r.passed).count();
        let blocking = results
            .iter()
            .filter(|r| !r.passed && r.severity.is_blocking())
            .count();

        ValidationSummary {
            total_rules: results.len(),
            passed,
            failed,
            blocking,
            results,
        }
    }
}

impl Default for SelfCorrectionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary of validation results
#[derive(Debug, Clone)]
pub struct ValidationSummary {
    /// Total rules checked
    pub total_rules: usize,
    /// Rules that passed
    pub passed: usize,
    /// Rules that failed
    pub failed: usize,
    /// Rules with blocking severity
    pub blocking: usize,
    /// All results
    pub results: Vec<ValidationResult>,
}

impl ValidationSummary {
    /// Check if all validations passed
    pub fn all_passed(&self) -> bool {
        self.failed == 0
    }

    /// Check if there are blocking issues
    pub fn is_blocked(&self) -> bool {
        self.blocking > 0
    }

    /// Get pass rate (0.0 - 1.0)
    pub fn pass_rate(&self) -> f64 {
        if self.total_rules == 0 {
            1.0
        } else {
            self.passed as f64 / self.total_rules as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = SelfCorrectionEngine::new();
        assert!(engine.rules.is_empty());
    }

    #[test]
    fn test_engine_with_gido_rules() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        assert!(!engine.rules.is_empty());
    }

    #[test]
    fn test_engine_validate_empty_rules() {
        let engine = SelfCorrectionEngine::new();
        let context = ValidationContext::new("feature");

        let results = engine.validate(&context);
        assert!(results.is_empty());
    }

    #[test]
    fn test_engine_validate_with_rules() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth")
            .with_spec("auth feature")
            .with_test("tests/auth_test.rs");

        let results = engine.validate(&context);

        // Should have results from registered rules
        assert!(!results.is_empty());
        // All should pass since we have spec and tests
        assert!(results.iter().all(|r| r.passed));
    }

    #[test]
    fn test_engine_get_feedback() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth"); // No spec, no tests

        let feedback = engine.get_feedback(&context);
        assert!(!feedback.is_empty());
    }

    #[test]
    fn test_engine_has_blocking_issues() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth"); // No spec, no tests

        assert!(engine.has_blocking_issues(&context));
    }

    #[test]
    fn test_engine_no_blocking_issues() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth")
            .with_spec("auth feature")
            .with_test("tests/auth_test.rs");

        assert!(!engine.has_blocking_issues(&context));
    }

    #[test]
    fn test_engine_format_feedback_passed() {
        let engine = SelfCorrectionEngine::new(); // No rules
        let context = ValidationContext::new("feature");

        let output = engine.format_feedback(&context);
        assert!(output.contains("passed"));
    }

    #[test]
    fn test_engine_format_feedback_failed() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth");

        let output = engine.format_feedback(&context);
        assert!(output.contains("K-TDD-001") || output.contains("K-SPEC-001"));
    }

    #[test]
    fn test_validation_summary() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth")
            .with_spec("auth")
            .with_test("test");

        let summary = engine.summary(&context);

        assert!(summary.all_passed());
        assert!(!summary.is_blocked());
        assert_eq!(summary.pass_rate(), 1.0);
    }

    #[test]
    fn test_validation_summary_failed() {
        let engine = SelfCorrectionEngine::with_gido_rules();
        let context = ValidationContext::new("auth");

        let summary = engine.summary(&context);

        assert!(!summary.all_passed());
        assert!(summary.is_blocked());
        assert!(summary.pass_rate() < 1.0);
    }
}
