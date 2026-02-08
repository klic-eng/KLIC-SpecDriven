//! Skill Generator tests

use gido::muse::generators::skill::SkillGenerator;
use gido::muse::generators::Generator;
use gido::muse::generators::SuggestionType;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_skill_from_pattern() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.8,
        description: "Users frequently ask to write tests before implementation".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0].title, "TDD Workflow Skill");
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Skill));
}

#[test]
fn test_skill_content_format() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-002".to_string(),
        confidence: 0.7,
        description: "Common pattern: cargo test before cargo build".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("# TDD Workflow Skill"));
    assert!(content.contains("## When to Use"));
    assert!(content.contains("## How to Use"));
}

#[test]
fn test_skill_from_sequence() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-001".to_string(),
        steps: vec!["cargo test".to_string(), "cargo build --release".to_string()],
        frequency: 5,
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].content.contains("cargo test"));
}

#[test]
fn test_skill_from_error_pattern() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: None,
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].title.contains("CompilationError"));
}
