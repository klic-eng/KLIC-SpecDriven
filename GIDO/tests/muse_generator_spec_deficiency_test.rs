//! Integration tests for SpecDeficiencyGenerator

use gido::muse::analyzers::AnalyzerResult;
use gido::muse::generators::{Generator, SpecDeficiencyGenerator, SuggestionType};

#[test]
fn test_generates_from_deficiency_description() {
    let gen = SpecDeficiencyGenerator::new();
    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "def-layer-0".to_string(),
        confidence: 0.85,
        description: "spec-deficiency 결핍 반복 패턴".to_string(),
    };

    let suggestions = gen.generate(&pattern);
    assert_eq!(suggestions.len(), 1);
    assert_eq!(suggestions[0].suggestion_type, SuggestionType::Rule);
    assert!(suggestions[0].title.contains("스펙 결핍 개선"));
    assert!(suggestions[0].confidence > 0.8);
}

#[test]
fn test_ignores_non_deficiency_patterns() {
    let gen = SpecDeficiencyGenerator::new();
    let pattern = AnalyzerResult::PatternDetected {
        pattern_id: "perf-001".to_string(),
        confidence: 0.9,
        description: "Performance optimization pattern".to_string(),
    };

    let suggestions = gen.generate(&pattern);
    assert!(suggestions.is_empty());
}

#[test]
fn test_generates_from_gap_error_pattern() {
    let gen = SpecDeficiencyGenerator::new();
    let pattern = AnalyzerResult::ErrorPattern {
        error_id: "gap-err-001".to_string(),
        error_type: "gap-analysis".to_string(),
        pattern: "Recurring missing requirements".to_string(),
        solution: None,
    };

    let suggestions = gen.generate(&pattern);
    assert_eq!(suggestions.len(), 1);
}

#[test]
fn test_generates_from_gap_sequence() {
    let gen = SpecDeficiencyGenerator::new();
    let pattern = AnalyzerResult::SequencePattern {
        sequence_id: "seq-gap-001".to_string(),
        steps: vec![
            "run gap analysis".to_string(),
            "find deficiency".to_string(),
            "fix requirement".to_string(),
        ],
        frequency: 4,
    };

    let suggestions = gen.generate(&pattern);
    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].content.contains("시퀀스"));
}

#[test]
fn test_generator_name() {
    let gen = SpecDeficiencyGenerator::new();
    assert_eq!(gen.name(), "SpecDeficiencyGenerator");
}

#[test]
fn test_engine_includes_spec_deficiency_generator() {
    use gido::muse::generators::GeneratorEngine;
    use gido::muse::memvid_store::MuseStore;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_muse_store() -> Arc<MuseStore> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join("gido_test_integration");
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join(format!("test_{}_{}.muse", std::process::id(), id));
        Arc::new(MuseStore::create(path).unwrap())
    }

    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);
    let patterns = vec![AnalyzerResult::PatternDetected {
        pattern_id: "def-mixed".to_string(),
        confidence: 0.7,
        description: "deficiency pattern in layer 0".to_string(),
    }];

    let suggestions = engine.generate_all(&patterns);
    // Should have at least one suggestion from SpecDeficiencyGenerator
    let spec_def = suggestions
        .iter()
        .find(|s| s.title.contains("스펙 결핍 개선"));
    assert!(
        spec_def.is_some(),
        "GeneratorEngine should produce spec deficiency suggestions"
    );
}
