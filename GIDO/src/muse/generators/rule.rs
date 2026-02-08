//! Rule Generator
//!
//! 빈번 패턴에서 CLAUDE.md 규칙 생성

use super::{Generator, Suggestion, SuggestionType};
use crate::muse::analyzers::AnalyzerResult;

/// 규칙 생성기
pub struct RuleGenerator {
    /// 최소 신뢰도 임계값
    min_confidence: f64,
}

impl RuleGenerator {
    /// 새 생성기
    pub fn new(min_confidence: f64) -> Self {
        Self { min_confidence }
    }

    /// 패턴에서 규칙 이름 추론
    fn infer_rule_name(&self, pattern: &AnalyzerResult) -> Option<String> {
        if pattern.confidence() < self.min_confidence {
            return None;
        }

        Some(match pattern {
            AnalyzerResult::PatternDetected { description, .. } => {
                if description.contains("test") && description.contains("first") {
                    "TDD First Rule".to_string()
                } else if description.contains("fmt") {
                    "Code Formatting Rule".to_string()
                } else if description.contains("commit") {
                    "Commit Convention Rule".to_string()
                } else {
                    "Best Practice Rule".to_string()
                }
            }
            AnalyzerResult::SequencePattern { steps, .. } => {
                format!("{} Workflow Rule", steps.join(" → "))
            }
            AnalyzerResult::ErrorPattern { error_type, .. } => {
                format!("{} Prevention Rule", error_type)
            }
        })
    }

    /// 규칙 심각도 추론
    fn infer_severity(&self, pattern: &AnalyzerResult) -> &str {
        match pattern {
            AnalyzerResult::ErrorPattern { error_type, .. } => {
                match error_type.as_str() {
                    "CompilationError" => "critical",
                    "BorrowCheckerError" => "high",
                    "TestFailure" => "medium",
                    _ => "low",
                }
            }
            AnalyzerResult::PatternDetected { confidence, .. } => {
                if *confidence >= 0.8 {
                    "high"
                } else if *confidence >= 0.6 {
                    "medium"
                } else {
                    "low"
                }
            }
            _ => "medium",
        }
    }

    /// 규칙 템플릿 생성
    fn generate_rule_template(&self, name: &str, pattern: &AnalyzerResult) -> String {
        let severity = self.infer_severity(pattern);
        let description = match pattern {
            AnalyzerResult::PatternDetected { description, .. } => description.as_str(),
            AnalyzerResult::SequencePattern { steps, .. } => &steps.join(" → "),
            AnalyzerResult::ErrorPattern { pattern, .. } => pattern.as_str(),
        };

        format!(r#"## Rule: {}

**Severity:** {}
**Pattern Source:** {}
**Confidence:** {:.2}

### Description

This rule was auto-generated from repeated patterns in your workflow.

### When to Apply

{} is frequently detected in your workflow. This rule helps maintain consistency.

### Implementation

```bash
# Suggested workflow
{}
```

### Enforcement

- **Manual:** Review this rule before starting work
- **Automated:** Consider adding as a pre-commit hook
- **Reminder:** GIDO will suggest this rule when applicable

### Related Patterns

- Pattern ID: `{}`
- See `.gido/muse/patterns.jsonl` for details
"#,
            name,
            severity.to_uppercase(),
            pattern.id(),
            pattern.confidence(),
            name,
            description,
            pattern.id()
        )
    }
}

impl Default for RuleGenerator {
    fn default() -> Self {
        Self::new(0.7) // 기본 임계값 0.7
    }
}

impl Generator for RuleGenerator {
    fn generate(&self, pattern: &AnalyzerResult) -> Vec<Suggestion> {
        let rule_name = match self.infer_rule_name(pattern) {
            Some(name) => name,
            None => return vec![],
        };

        let content = self.generate_rule_template(&rule_name, pattern);

        vec![Suggestion::new(
            SuggestionType::Rule,
            rule_name,
            content,
            pattern.confidence(),
            Some(pattern.id().to_string()),
        )]
    }

    fn name(&self) -> &str {
        "RuleGenerator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infer_severity_compilation() {
        let generator = RuleGenerator::new(0.5);

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "error".to_string(),
            solution: None,
        };

        assert_eq!(generator.infer_severity(&pattern), "critical");
    }

    #[test]
    fn test_infer_severity_test() {
        let generator = RuleGenerator::new(0.5);

        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-002".to_string(),
            error_type: "TestFailure".to_string(),
            pattern: "fail".to_string(),
            solution: None,
        };

        assert_eq!(generator.infer_severity(&pattern), "medium");
    }
}
