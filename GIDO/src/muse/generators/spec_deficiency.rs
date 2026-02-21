//! Spec Deficiency Generator
//!
//! Generates suggestions from spec-deficiency domain instincts.
//! Follows the SkillGenerator pattern.

use super::{Generator, Suggestion, SuggestionType};
use crate::muse::analyzers::AnalyzerResult;

/// Generates suggestions from spec-deficiency patterns.
pub struct SpecDeficiencyGenerator;

impl SpecDeficiencyGenerator {
    pub fn new() -> Self {
        Self
    }

    /// Check if a pattern is relevant to spec deficiency.
    fn is_spec_deficiency_pattern(pattern: &AnalyzerResult) -> bool {
        match pattern {
            AnalyzerResult::PatternDetected { description, .. } => {
                description.contains("deficiency")
                    || description.contains("결핍")
                    || description.contains("spec-deficiency")
                    || description.contains("gap")
            }
            AnalyzerResult::ErrorPattern { error_type: et, .. } => {
                et.contains("deficiency") || et.contains("gap")
            }
            AnalyzerResult::SequencePattern { steps, .. } => steps
                .iter()
                .any(|s| s.contains("deficiency") || s.contains("gap")),
        }
    }

    /// Generate a spec-deficiency suggestion template.
    fn generate_template(&self, pattern: &AnalyzerResult) -> String {
        let (desc, confidence) = match pattern {
            AnalyzerResult::PatternDetected {
                description,
                confidence,
                ..
            } => (description.as_str(), *confidence),
            AnalyzerResult::ErrorPattern { pattern: p, .. } => (p.as_str(), 0.5),
            AnalyzerResult::SequencePattern {
                steps, frequency, ..
            } => {
                let desc = steps.join(" → ");
                return format!(
                    "스펙 결핍 패턴 시퀀스 감지: {} (빈도: {}회)\n\
                     권장: 반복 결핍 카테고리에 요구사항 보강",
                    desc, frequency
                );
            }
        };

        format!(
            "스펙 결핍 패턴 감지: {}\n\
             신뢰도: {:.0}%\n\
             권장: 해당 레이어 요구사항 보강 또는 백로그 관리",
            desc,
            confidence * 100.0
        )
    }
}

impl Default for SpecDeficiencyGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl Generator for SpecDeficiencyGenerator {
    fn generate(&self, pattern: &AnalyzerResult) -> Vec<Suggestion> {
        if !Self::is_spec_deficiency_pattern(pattern) {
            return vec![];
        }

        let content = self.generate_template(pattern);
        let title = format!("스펙 결핍 개선: {}", pattern.id());

        vec![Suggestion::new(
            SuggestionType::Rule,
            title,
            content,
            pattern.confidence(),
            Some(pattern.id().to_string()),
        )]
    }

    fn name(&self) -> &str {
        "SpecDeficiencyGenerator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generates_from_deficiency_pattern() {
        let gen = SpecDeficiencyGenerator::new();
        let pattern = AnalyzerResult::PatternDetected {
            pattern_id: "def-001".to_string(),
            confidence: 0.8,
            description: "spec-deficiency layer 0 결핍 반복".to_string(),
        };

        let suggestions = gen.generate(&pattern);
        assert_eq!(suggestions.len(), 1);
        assert_eq!(suggestions[0].suggestion_type, SuggestionType::Rule);
        assert!(suggestions[0].title.contains("스펙 결핍 개선"));
    }

    #[test]
    fn test_skips_unrelated_patterns() {
        let gen = SpecDeficiencyGenerator::new();
        let pattern = AnalyzerResult::PatternDetected {
            pattern_id: "other-001".to_string(),
            confidence: 0.9,
            description: "refactoring pattern detected".to_string(),
        };

        let suggestions = gen.generate(&pattern);
        assert!(suggestions.is_empty());
    }

    #[test]
    fn test_generates_from_error_pattern() {
        let gen = SpecDeficiencyGenerator::new();
        let pattern = AnalyzerResult::ErrorPattern {
            error_id: "err-gap-001".to_string(),
            error_type: "gap-analysis-failure".to_string(),
            pattern: "missing requirements in functional layer".to_string(),
            solution: Some("Add functional requirements".to_string()),
        };

        let suggestions = gen.generate(&pattern);
        assert_eq!(suggestions.len(), 1);
    }

    #[test]
    fn test_generates_from_sequence_with_gap() {
        let gen = SpecDeficiencyGenerator::new();
        let pattern = AnalyzerResult::SequencePattern {
            sequence_id: "seq-001".to_string(),
            steps: vec![
                "analyze gap".to_string(),
                "fix deficiency".to_string(),
                "re-analyze".to_string(),
            ],
            frequency: 5,
        };

        let suggestions = gen.generate(&pattern);
        assert_eq!(suggestions.len(), 1);
        assert!(suggestions[0].content.contains("시퀀스"));
    }
}
