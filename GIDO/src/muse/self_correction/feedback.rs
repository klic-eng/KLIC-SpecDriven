//! Instructive Feedback Types

use serde::{Deserialize, Serialize};

/// Correction step
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CorrectionStep {
    /// Step number + title (e.g., "1. Write tests")
    pub step: String,
    /// Detailed description
    pub description: String,
    /// Command to execute (optional)
    pub command: Option<String>,
}

/// Instructive feedback (RESEEK style)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InstructiveFeedback {
    /// What is the issue
    pub issue: String,
    /// Why it's an issue (rule ID, etc.)
    pub reason: String,
    /// How to fix it (step by step)
    pub corrections: Vec<CorrectionStep>,
    /// Example code (optional)
    pub example: Option<String>,
    /// Related documentation/links (optional)
    pub references: Vec<String>,
}

impl InstructiveFeedback {
    /// Create new feedback
    pub fn new(issue: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            issue: issue.into(),
            reason: reason.into(),
            corrections: Vec::new(),
            example: None,
            references: Vec::new(),
        }
    }

    /// Add correction step
    pub fn with_correction(
        mut self,
        step: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        let step_num = self.corrections.len() + 1;
        self.corrections.push(CorrectionStep {
            step: format!("{}. {}", step_num, step.into()),
            description: description.into(),
            command: None,
        });
        self
    }

    /// Add correction step with command
    pub fn with_command(
        mut self,
        step: impl Into<String>,
        description: impl Into<String>,
        command: impl Into<String>,
    ) -> Self {
        let step_num = self.corrections.len() + 1;
        self.corrections.push(CorrectionStep {
            step: format!("{}. {}", step_num, step.into()),
            description: description.into(),
            command: Some(command.into()),
        });
        self
    }

    /// Add example
    pub fn with_example(mut self, example: impl Into<String>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// Add reference
    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.references.push(reference.into());
        self
    }

    /// Generate formatted output
    pub fn format(&self) -> String {
        use colored::Colorize;

        let mut output = String::new();

        // Header
        output.push_str(&format!(
            "{}\n",
            format!("⚠️ {}", self.issue).yellow().bold()
        ));
        output.push_str(&format!(
            "{}\n\n",
            format!("Cause: {}", self.reason).dimmed()
        ));

        // Correction steps
        if !self.corrections.is_empty() {
            output.push_str(&format!("{}\n", "Solution:".green().bold()));
            for correction in &self.corrections {
                output.push_str(&format!("{}\n", correction.step));
                output.push_str(&format!("   - {}\n", correction.description));
                if let Some(cmd) = &correction.command {
                    output.push_str(&format!("   $ {}\n", cmd.cyan()));
                }
            }
            output.push('\n');
        }

        // Example
        if let Some(example) = &self.example {
            output.push_str(&format!("{}\n", "Example:".green()));
            output.push_str(&format!("```\n{}\n```\n", example));
        }

        // References
        if !self.references.is_empty() {
            output.push_str(&format!("\n{}\n", "Related docs:".dimmed()));
            for reference in &self.references {
                output.push_str(&format!("  - {}\n", reference));
            }
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feedback_creation() {
        let feedback = InstructiveFeedback::new("No tests", "K-TDD-001 violation")
            .with_correction("Write tests", "Write failing tests first")
            .with_command("Run tests", "Verify with cargo test", "cargo test")
            .with_example("assert!(result.is_ok());");

        assert_eq!(feedback.issue, "No tests");
        assert_eq!(feedback.corrections.len(), 2);
        assert!(feedback.example.is_some());
    }

    #[test]
    fn test_feedback_builder_chain() {
        let feedback = InstructiveFeedback::new("Issue", "Reason")
            .with_correction("Step 1", "Do this")
            .with_correction("Step 2", "Do that")
            .with_command("Step 3", "Run this", "echo done")
            .with_example("code example")
            .with_reference("doc link");

        assert_eq!(feedback.corrections.len(), 3);
        assert_eq!(feedback.corrections[0].step, "1. Step 1");
        assert_eq!(feedback.corrections[1].step, "2. Step 2");
        assert_eq!(feedback.corrections[2].step, "3. Step 3");
        assert!(feedback.corrections[2].command.is_some());
        assert!(feedback.example.is_some());
        assert_eq!(feedback.references.len(), 1);
    }

    #[test]
    fn test_feedback_format() {
        let feedback =
            InstructiveFeedback::new("Problem", "Reason").with_correction("Step1", "Description1");

        let formatted = feedback.format();
        assert!(formatted.contains("Problem"));
        assert!(formatted.contains("Reason"));
        assert!(formatted.contains("Step1"));
        assert!(formatted.contains("Description1"));
    }

    #[test]
    fn test_feedback_format_with_command() {
        let feedback = InstructiveFeedback::new("Issue", "Reason").with_command(
            "Build",
            "Run build",
            "cargo build",
        );

        let formatted = feedback.format();
        assert!(formatted.contains("cargo build"));
    }

    #[test]
    fn test_feedback_format_with_example() {
        let feedback = InstructiveFeedback::new("Issue", "Reason").with_example("fn main() {}");

        let formatted = feedback.format();
        assert!(formatted.contains("fn main() {}"));
        assert!(formatted.contains("Example"));
    }

    #[test]
    fn test_feedback_format_with_references() {
        let feedback = InstructiveFeedback::new("Issue", "Reason")
            .with_reference("https://docs.rs")
            .with_reference("CONTRIBUTING.md");

        let formatted = feedback.format();
        assert!(formatted.contains("https://docs.rs"));
        assert!(formatted.contains("CONTRIBUTING.md"));
        assert!(formatted.contains("Related docs"));
    }

    #[test]
    fn test_correction_step_serialization() {
        let step = CorrectionStep {
            step: "1. Test".to_string(),
            description: "Write test".to_string(),
            command: Some("cargo test".to_string()),
        };

        let json = serde_json::to_string(&step).unwrap();
        let decoded: CorrectionStep = serde_json::from_str(&json).unwrap();
        assert_eq!(step, decoded);
    }

    #[test]
    fn test_feedback_serialization() {
        let feedback = InstructiveFeedback::new("Issue", "Reason")
            .with_correction("Step", "Desc")
            .with_example("code");

        let json = serde_json::to_string(&feedback).unwrap();
        let decoded: InstructiveFeedback = serde_json::from_str(&json).unwrap();
        assert_eq!(feedback, decoded);
    }

    #[test]
    fn test_empty_feedback() {
        let feedback = InstructiveFeedback::new("Issue", "Reason");

        assert!(feedback.corrections.is_empty());
        assert!(feedback.example.is_none());
        assert!(feedback.references.is_empty());
    }
}
