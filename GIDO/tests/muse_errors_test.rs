// tests/muse_errors_test.rs
use gido::muse::errors::{ErrorLearning, ErrorPattern};

#[test]
fn test_error_pattern_creation() {
    let pattern = ErrorPattern {
        id: "error-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: "add semicolon at end of line".to_string(),
        occurrence_count: 1,
        last_seen: chrono::Utc::now(),
    };

    assert_eq!(pattern.error_type, "CompilationError");
}

#[tokio::test]
async fn test_error_learning_track_occurrence() {
    let mut learning = ErrorLearning::new();

    learning
        .track("CompilationError", "missing semicolon")
        .await
        .unwrap();

    let patterns = learning.get_patterns("CompilationError").unwrap();
    assert_eq!(patterns.len(), 1);
    assert_eq!(patterns[0].occurrence_count, 1);
}

#[tokio::test]
async fn test_error_learning_increment_count() {
    let mut learning = ErrorLearning::new();

    // 같은 에러 두 번 추적
    learning
        .track("CompilationError", "missing semicolon")
        .await
        .unwrap();
    learning
        .track("CompilationError", "missing semicolon")
        .await
        .unwrap();

    let patterns = learning.get_patterns("CompilationError").unwrap();
    assert_eq!(patterns[0].occurrence_count, 2);
}
