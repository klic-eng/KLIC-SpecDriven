//! Hook Generator tests

use gido::muse::generators::hook::HookGenerator;
use gido::muse::generators::Generator;
use gido::muse::generators::SuggestionType;
use gido::muse::analyzers::AnalyzerResult;

#[test]
fn test_hook_from_error_pattern() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].title.contains("Prevention Hook"));
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Hook));
}

#[test]
fn test_hook_script_generation() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-002".to_string(),
        error_type: "TestFailure".to_string(),
        pattern: "test before implementation".to_string(),
        solution: Some("write test first".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    let content = &suggestions[0].content;
    assert!(content.contains("#!/bin/bash"));
    assert!(content.contains("PreToolUse"));
}

#[test]
fn test_hook_from_sequence_pattern() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-001".to_string(),
        steps: vec!["cargo test".to_string(), "cargo build".to_string()],
        frequency: 5, // high frequency
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(suggestions[0].suggestion_type, SuggestionType::Hook));
}

#[test]
fn test_hook_below_threshold() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "pattern-001".to_string(),
        confidence: 0.3, // low confidence
        description: "low confidence pattern".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    // low confidence patterns should not generate hooks
    assert_eq!(suggestions.len(), 0);
}
