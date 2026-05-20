//! Phase 4 Pattern Generators 완료 검증

use gido::muse::analyzers::AnalyzerResult;
use gido::muse::generators::{Generator, HookGenerator, RuleGenerator, SkillGenerator};
use gido::muse::generators::{GeneratorEngine, SuggestionType};
use gido::muse::memvid_store::MuseStore;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Create a temporary MuseStore for testing
fn temp_muse_store() -> Arc<MuseStore> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_test_integration");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
    Arc::new(MuseStore::create(path).unwrap())
}

#[test]
fn test_phase4_skill_generator() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "test-001".to_string(),
        confidence: 0.8,
        description: "TDD pattern detected".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(
        suggestions[0].suggestion_type,
        SuggestionType::Skill
    ));
    // Check for skill template elements
    assert!(suggestions[0].content.contains("# "));
    assert!(suggestions[0].content.contains("## When to Use"));
    assert!(suggestions[0].content.contains("## How to Use"));
}

#[test]
fn test_phase4_rule_generator() {
    let generator = RuleGenerator::new(0.7);

    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "rule-001".to_string(),
        confidence: 0.9,
        description: "Always format code".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(
        suggestions[0].suggestion_type,
        SuggestionType::Rule
    ));
    assert!(suggestions[0].content.contains("## Rule:"));
}

#[test]
fn test_phase4_hook_generator() {
    let generator = HookGenerator::new();

    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(
        suggestions[0].suggestion_type,
        SuggestionType::Hook
    ));
    assert!(suggestions[0].content.contains("#!/bin/bash"));
}

#[tokio::test]
async fn test_phase4_full_generation_workflow() {
    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);

    let patterns = vec![
        AnalyzerResult::PatternDetected {
            pattern_id: "pat-001".to_string(),
            confidence: 0.9,
            description: "TDD workflow pattern".to_string(),
        },
        AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "semicolon error".to_string(),
            solution: Some("add semicolon".to_string()),
        },
        AnalyzerResult::SequencePattern {
            sequence_id: "seq-001".to_string(),
            steps: vec!["cargo test".to_string(), "cargo build".to_string()],
            frequency: 5,
        },
    ];

    let suggestions = engine.generate_all(&patterns);

    // Should have at least some suggestions
    assert!(!suggestions.is_empty());

    // Verify different types are generated
    let has_skill = suggestions
        .iter()
        .any(|s| matches!(s.suggestion_type, SuggestionType::Skill));
    let has_rule = suggestions
        .iter()
        .any(|s| matches!(s.suggestion_type, SuggestionType::Rule));
    let has_hook = suggestions
        .iter()
        .any(|s| matches!(s.suggestion_type, SuggestionType::Hook));

    assert!(
        has_skill || has_rule || has_hook,
        "At least one suggestion type should be generated"
    );
}

#[test]
fn test_phase4_skill_from_sequence() {
    let generator = SkillGenerator::new();

    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-001".to_string(),
        steps: vec![
            "cargo test".to_string(),
            "cargo build --release".to_string(),
        ],
        frequency: 5,
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].content.contains("cargo test"));
}

#[test]
fn test_phase4_rule_threshold_filtering() {
    let generator = RuleGenerator::new(0.8);

    // Low confidence pattern - should be filtered out
    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "low-001".to_string(),
        confidence: 0.5,
        description: "Low confidence pattern".to_string(),
    };

    let suggestions = generator.generate(&pattern);

    // Should be empty due to threshold
    assert_eq!(suggestions.len(), 0);
}

#[test]
fn test_phase4_hook_from_sequence() {
    let generator = HookGenerator::new();

    // High frequency sequence should generate hook
    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-002".to_string(),
        steps: vec!["read".to_string(), "edit".to_string(), "test".to_string()],
        frequency: 5,
    };

    let suggestions = generator.generate(&pattern);

    assert_eq!(suggestions.len(), 1);
    assert!(matches!(
        suggestions[0].suggestion_type,
        SuggestionType::Hook
    ));
}

#[test]
fn test_phase4_all_generators_use_confidence() {
    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);

    // Very low confidence pattern
    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "low-002".to_string(),
        confidence: 0.1,
        description: "Rare pattern".to_string(),
    };

    let suggestions = engine.generate_all(&[pattern]);

    // Some generators may not produce suggestions for low confidence
    // This test verifies the system handles various confidence levels
    assert!(!suggestions.is_empty());
    assert!(suggestions
        .iter()
        .all(|s| (s.confidence - 0.1).abs() < f64::EPSILON));
}
