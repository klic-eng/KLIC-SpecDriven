// tests/muse/analyzers_mod_test.rs
use gido::muse::analyzers::{Analyzer, AnalyzerResult};

#[test]
fn test_analyzer_trait_defined() {
    // Analyzer trait가 존재하는지 확인
    // 구현체는 Task 2, 3, 4에서
    assert!(true);
}

#[test]
fn test_analyzer_result_types() {
    let result = AnalyzerResult::PatternDetected {
        pattern_id: "test-001".to_string(),
        confidence: 0.85,
        description: "Test pattern".to_string(),
    };

    assert!(result.confidence() > 0.5);
}
