//! Rule Generator tests

use gido::muse::generators::rule::RuleGenerator;
use gido::muse::generators::Generator;
use gido::muse::generators::SuggestionType;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_rule_from_high_frequency_pattern() {
    let generator = RuleGenerator::new(0.7);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.9,
        description: "Always write tests first before implementation".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0].title, "TDD First Rule");
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Rule));
}

#[test]
fn test_rule_below_threshold() {
    let generator = RuleGenerator::new(0.8);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-002".to_string(),
        confidence: 0.7,
        description: "Sometimes write tests".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    // 임계값 미만이면 빈 결과
    assert_eq!(suggestions.len(), 0);
}

#[test]
fn test_rule_content_format() {
    let generator = RuleGenerator::new(0.5);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-003".to_string(),
        confidence: 0.8,
        description: "Run cargo fmt before commit".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("## Rule:"));
    assert!(content.contains("**Severity:**"));
    assert!(content.contains("**Pattern Source:**"));
}

#[test]
fn test_rule_from_error_pattern() {
    let generator = RuleGenerator::new(0.5);

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].title.contains("Prevention"));
}
