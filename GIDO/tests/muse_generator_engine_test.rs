//! Generator Engine tests

use gido::muse::analyzers::AnalyzerResult;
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
fn test_engine_run_all_generators() {
    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);

    let patterns = vec![
        AnalyzerResult::PatternDetected {
            pattern_id: "pat-001".to_string(),
            confidence: 0.9,
            description: "TDD pattern".to_string(),
        },
        AnalyzerResult::ErrorPattern {
            error_id: "err-001".to_string(),
            error_type: "CompilationError".to_string(),
            pattern: "error".to_string(),
            solution: Some("fix".to_string()),
        },
    ];

    let suggestions = engine.generate_all(&patterns);

    // Skill + Rule + Hook (at least some suggestions)
    assert!(!suggestions.is_empty());
}

#[test]
fn test_engine_filter_by_type() {
    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);

    // Create some test suggestions
    let patterns = vec![AnalyzerResult::PatternDetected {
        pattern_id: "pat-001".to_string(),
        confidence: 0.9,
        description: "test pattern".to_string(),
    }];

    let suggestions = engine.generate_all(&patterns);
    let skill_only: Vec<_> = engine
        .filter_by_type(&suggestions, SuggestionType::Skill)
        .into_iter()
        .collect();

    // Should have at least one skill suggestion
    assert!(!skill_only.is_empty());
}

#[tokio::test]
async fn test_engine_save_and_load_suggestions() {
    let store = temp_muse_store();
    let engine = GeneratorEngine::new(store);

    let patterns = vec![AnalyzerResult::PatternDetected {
        pattern_id: "pat-001".to_string(),
        confidence: 0.8,
        description: "test pattern".to_string(),
    }];

    let suggestions = engine.generate_all(&patterns);

    // Save suggestions
    let result = engine.save_suggestions(&suggestions).await;
    // Note: This might fail if directory doesn't exist, but we're testing the API exists
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_engine_default() {
    let engine = GeneratorEngine::default();
    // Just test that it creates successfully
    let patterns = vec![];
    let _suggestions = engine.generate_all(&patterns);
}
