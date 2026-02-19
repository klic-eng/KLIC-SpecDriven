//! Feedback Templates
//!
//! Pre-defined templates for common feedback scenarios

use super::feedback::InstructiveFeedback;

/// Feedback templates for common validation issues
pub struct FeedbackTemplates;

impl FeedbackTemplates {
    /// K-TDD-001: Missing tests
    pub fn missing_tests(feature_name: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("No tests found for '{}'", feature_name),
            "K-TDD-001 violation: Tests must be written before production code",
        )
        .with_correction(
            "Write failing test",
            format!(
                "Create test file for '{}' with failing test case",
                feature_name
            ),
        )
        .with_command(
            "Run test to verify failure",
            "Confirm test fails as expected",
            "cargo test",
        )
        .with_reference("K-TDD-001: Test-first development")
    }

    /// K-SPEC-001: Implementation without spec
    pub fn no_spec_requirement(feature_desc: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("Feature '{}' not found in requirements.md", feature_desc),
            "K-SPEC-001 violation: All features must be specified in requirements.md",
        )
        .with_correction(
            "Add requirement",
            "Add EARS + RFC 2119 formatted requirement to requirements.md",
        )
        .with_example("WHEN user submits form THE SYSTEM SHALL validate input (MUST)")
        .with_reference("K-SPEC-001: Spec-driven development")
    }

    /// K-SEC-001: Hardcoded secret
    pub fn hardcoded_secret(secret_type: &str, location: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(
            format!("Hardcoded {} detected", secret_type),
            format!("K-SEC-001 violation at {}", location),
        )
        .with_correction(
            "Use environment variable",
            format!("Replace hardcoded {} with env var lookup", secret_type),
        )
        .with_example("let api_key = std::env::var(\"API_KEY\").expect(\"API_KEY must be set\");")
        .with_reference("K-SEC-001: No hardcoded secrets")
    }

    /// Generic validation failure
    pub fn generic_validation(rule_id: &str, issue: &str, suggestion: &str) -> InstructiveFeedback {
        InstructiveFeedback::new(issue.to_string(), format!("Rule {} violation", rule_id))
            .with_correction("Fix the issue", suggestion)
            .with_reference(rule_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_missing_tests_template() {
        let feedback = FeedbackTemplates::missing_tests("user_auth");

        assert!(feedback.issue.contains("user_auth"));
        assert!(feedback.reason.contains("K-TDD-001"));
        assert!(!feedback.corrections.is_empty());
    }

    #[test]
    fn test_no_spec_template() {
        let feedback = FeedbackTemplates::no_spec_requirement("login");

        assert!(feedback.issue.contains("login"));
        assert!(feedback.reason.contains("K-SPEC-001"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_hardcoded_secret_template() {
        let feedback = FeedbackTemplates::hardcoded_secret("API key", "src/config.rs:42");

        assert!(feedback.issue.contains("API key"));
        assert!(feedback.reason.contains("K-SEC-001"));
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_generic_template() {
        let feedback = FeedbackTemplates::generic_validation(
            "K-QUAL-001",
            "Cyclomatic complexity too high",
            "Refactor into smaller functions",
        );

        assert!(feedback.issue.contains("complexity"));
        assert!(feedback.reason.contains("K-QUAL-001"));
    }
}
