//! Validation Rules
//!
//! Rules for validating proposals and generating feedback

use super::feedback::InstructiveFeedback;
use serde::{Deserialize, Serialize};

/// Validation severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    /// Critical - blocks progress
    Critical,
    /// High - requires confirmation
    High,
    /// Medium - warning
    Medium,
    /// Low - suggestion
    Low,
}

impl Severity {
    /// Get severity icon
    pub fn icon(&self) -> &'static str {
        match self {
            Severity::Critical => "🚫",
            Severity::High => "⚠️",
            Severity::Medium => "⚡",
            Severity::Low => "💡",
        }
    }

    /// Check if this severity blocks execution
    pub fn is_blocking(&self) -> bool {
        matches!(self, Severity::Critical | Severity::High)
    }
}

/// Result of validation (enum-based design per spec)
#[derive(Debug, Clone)]
pub enum ValidationResult {
    /// Validation passed
    Pass {
        /// Rule ID that was validated
        rule_id: String,
    },
    /// Validation failed (critical error)
    Fail {
        /// Rule ID that was validated
        rule_id: String,
        /// Severity of failure
        severity: Severity,
        /// Instructive feedback for correction
        feedback: InstructiveFeedback,
    },
    /// Needs correction (can be auto-fixed)
    NeedsCorrection {
        /// Rule ID that was validated
        rule_id: String,
        /// Instructive feedback for correction
        feedback: InstructiveFeedback,
        /// Whether this can be auto-fixed
        auto_fix: bool,
    },
}

impl ValidationResult {
    /// Create passing result
    pub fn pass(rule_id: impl Into<String>) -> Self {
        Self::Pass {
            rule_id: rule_id.into(),
        }
    }

    /// Create failing result
    pub fn fail(
        rule_id: impl Into<String>,
        severity: Severity,
        feedback: InstructiveFeedback,
    ) -> Self {
        Self::Fail {
            rule_id: rule_id.into(),
            severity,
            feedback,
        }
    }

    /// Create needs correction result
    pub fn needs_correction(
        rule_id: impl Into<String>,
        feedback: InstructiveFeedback,
        auto_fix: bool,
    ) -> Self {
        Self::NeedsCorrection {
            rule_id: rule_id.into(),
            feedback,
            auto_fix,
        }
    }

    /// Check if this is a failure (not pass)
    pub fn is_fail(&self) -> bool {
        !matches!(self, ValidationResult::Pass { .. })
    }

    /// Get feedback if available
    pub fn feedback(&self) -> Option<&InstructiveFeedback> {
        match self {
            ValidationResult::Pass { .. } => None,
            ValidationResult::Fail { feedback, .. } => Some(feedback),
            ValidationResult::NeedsCorrection { feedback, .. } => Some(feedback),
        }
    }

    /// Get rule ID
    pub fn rule_id(&self) -> &str {
        match self {
            ValidationResult::Pass { rule_id } => rule_id,
            ValidationResult::Fail { rule_id, .. } => rule_id,
            ValidationResult::NeedsCorrection { rule_id, .. } => rule_id,
        }
    }

    /// Get severity if failed
    pub fn severity(&self) -> Option<Severity> {
        match self {
            ValidationResult::Pass { .. } => None,
            ValidationResult::Fail { severity, .. } => Some(*severity),
            ValidationResult::NeedsCorrection { .. } => Some(Severity::Medium),
        }
    }

    /// Check if passed
    pub fn passed(&self) -> bool {
        matches!(self, ValidationResult::Pass { .. })
    }

    /// Check if has blocking severity
    pub fn is_blocking(&self) -> bool {
        self.severity().map(|s| s.is_blocking()).unwrap_or(false)
    }
}

/// Validation rule trait
pub trait ValidationRule: Send + Sync {
    /// Rule ID (e.g., "K-TDD-001")
    fn id(&self) -> &str;

    /// Rule description
    fn description(&self) -> &str;

    /// Default severity
    fn severity(&self) -> Severity;

    /// Validate and return result
    fn validate(&self, context: &ValidationContext) -> ValidationResult;
}

/// Context for validation
#[derive(Debug, Clone)]
pub struct ValidationContext {
    /// Feature being validated
    pub feature_name: String,
    /// Related spec content
    pub spec_content: Option<String>,
    /// Related code paths
    pub code_paths: Vec<String>,
    /// Test paths
    pub test_paths: Vec<String>,
    /// Additional metadata
    pub metadata: std::collections::HashMap<String, String>,
}

impl ValidationContext {
    /// Create new context
    pub fn new(feature_name: impl Into<String>) -> Self {
        Self {
            feature_name: feature_name.into(),
            spec_content: None,
            code_paths: Vec::new(),
            test_paths: Vec::new(),
            metadata: std::collections::HashMap::new(),
        }
    }

    /// Add spec content
    pub fn with_spec(mut self, content: impl Into<String>) -> Self {
        self.spec_content = Some(content.into());
        self
    }

    /// Add code path
    pub fn with_code(mut self, path: impl Into<String>) -> Self {
        self.code_paths.push(path.into());
        self
    }

    /// Add test path
    pub fn with_test(mut self, path: impl Into<String>) -> Self {
        self.test_paths.push(path.into());
        self
    }
}

/// K-TDD-001: Test-first development
pub struct TddRule;

impl ValidationRule for TddRule {
    fn id(&self) -> &str {
        "K-TDD-001"
    }

    fn description(&self) -> &str {
        "Tests must be written before production code"
    }

    fn severity(&self) -> Severity {
        Severity::Critical
    }

    fn validate(&self, context: &ValidationContext) -> ValidationResult {
        // Check if tests exist for the feature
        let has_tests = !context.test_paths.is_empty();

        if has_tests {
            ValidationResult::pass(self.id())
        } else {
            let feedback =
                super::templates::FeedbackTemplates::find(self.id(), &context.feature_name)
                    .unwrap_or_else(|| {
                        super::templates::FeedbackTemplates::missing_tests(&context.feature_name)
                    });
            ValidationResult::fail(self.id(), self.severity(), feedback)
        }
    }
}

/// K-SPEC-001: Spec-driven development
pub struct SpecRule;

impl ValidationRule for SpecRule {
    fn id(&self) -> &str {
        "K-SPEC-001"
    }

    fn description(&self) -> &str {
        "All features must be specified in requirements.md"
    }

    fn severity(&self) -> Severity {
        Severity::Critical
    }

    fn validate(&self, context: &ValidationContext) -> ValidationResult {
        // Check if spec content mentions the feature
        let has_spec = context
            .spec_content
            .as_ref()
            .map(|s| s.contains(&context.feature_name))
            .unwrap_or(false);

        if has_spec {
            ValidationResult::pass(self.id())
        } else {
            let feedback =
                super::templates::FeedbackTemplates::find(self.id(), &context.feature_name)
                    .unwrap_or_else(|| {
                        super::templates::FeedbackTemplates::no_spec_requirement(
                            &context.feature_name,
                        )
                    });
            ValidationResult::fail(self.id(), self.severity(), feedback)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_blocking() {
        assert!(Severity::Critical.is_blocking());
        assert!(Severity::High.is_blocking());
        assert!(!Severity::Medium.is_blocking());
        assert!(!Severity::Low.is_blocking());
    }

    #[test]
    fn test_severity_icons() {
        assert_eq!(Severity::Critical.icon(), "🚫");
        assert_eq!(Severity::High.icon(), "⚠️");
        assert_eq!(Severity::Medium.icon(), "⚡");
        assert_eq!(Severity::Low.icon(), "💡");
    }

    #[test]
    fn test_validation_result_pass() {
        let result = ValidationResult::pass("TEST-001");
        assert!(result.passed());
        assert!(!result.is_fail());
        assert!(result.feedback().is_none());
        assert_eq!(result.rule_id(), "TEST-001");
    }

    #[test]
    fn test_validation_result_fail() {
        let feedback = InstructiveFeedback::new("Issue", "Reason");
        let result = ValidationResult::fail("TEST-001", Severity::High, feedback);

        assert!(result.is_fail());
        assert!(!result.passed());
        assert!(result.feedback().is_some());
        assert!(result.is_blocking());
        assert_eq!(result.rule_id(), "TEST-001");
    }

    #[test]
    fn test_validation_result_needs_correction() {
        let feedback = InstructiveFeedback::new("Issue", "Reason");
        let result = ValidationResult::needs_correction("TEST-001", feedback, true);

        assert!(result.is_fail());
        assert!(!result.passed());
        assert!(result.feedback().is_some());
        // NeedsCorrection has Medium severity which is non-blocking
        assert!(!result.is_blocking());
    }

    #[test]
    fn test_tdd_rule_passes_with_tests() {
        let rule = TddRule;
        let context = ValidationContext::new("auth").with_test("tests/auth_test.rs");

        let result = rule.validate(&context);
        assert!(result.passed());
    }

    #[test]
    fn test_tdd_rule_fails_without_tests() {
        let rule = TddRule;
        let context = ValidationContext::new("auth");

        let result = rule.validate(&context);
        assert!(result.is_fail());
        assert!(result.is_blocking());
    }

    #[test]
    fn test_spec_rule_passes_with_spec() {
        let rule = SpecRule;
        let context =
            ValidationContext::new("login").with_spec("The login feature SHALL authenticate users");

        let result = rule.validate(&context);
        assert!(result.passed());
    }

    #[test]
    fn test_spec_rule_fails_without_spec() {
        let rule = SpecRule;
        let context = ValidationContext::new("login");

        let result = rule.validate(&context);
        assert!(result.is_fail());
        assert!(result.is_blocking());
    }

    #[test]
    fn test_context_builder() {
        let context = ValidationContext::new("feature")
            .with_spec("spec content")
            .with_code("src/feature.rs")
            .with_test("tests/feature_test.rs");

        assert_eq!(context.feature_name, "feature");
        assert!(context.spec_content.is_some());
        assert_eq!(context.code_paths.len(), 1);
        assert_eq!(context.test_paths.len(), 1);
    }
}
