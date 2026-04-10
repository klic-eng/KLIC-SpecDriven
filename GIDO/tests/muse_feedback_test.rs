//! Feedback system tests

use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};

#[test]
fn test_feedback_creation() {
    let feedback = Feedback::new("sug-001".to_string(), FeedbackAction::Accept, None);

    assert_eq!(feedback.suggestion_id, "sug-001");
    assert!(matches!(feedback.action, FeedbackAction::Accept));
}

#[test]
fn test_confidence_update_accept() {
    let initial_confidence = 0.5;
    let action = FeedbackAction::Accept;

    let new_confidence = action.update_confidence(initial_confidence);

    assert_eq!(new_confidence, 0.6); // +0.1
}

#[test]
fn test_confidence_update_reject() {
    let initial_confidence = 0.5;
    let action = FeedbackAction::Reject;

    let new_confidence = action.update_confidence(initial_confidence);

    assert_eq!(new_confidence, 0.3); // -0.2
}

#[test]
fn test_confidence_bounds() {
    // Accept 후에도 1.0 초과하지 않음
    let action = FeedbackAction::Accept;
    assert_eq!(action.update_confidence(0.95), 1.0);

    // Reject 후에도 0.0 미만이 아니지 않음
    let action = FeedbackAction::Reject;
    assert_eq!(action.update_confidence(0.1), 0.0);
}

#[tokio::test]
async fn test_feedback_store_save_and_load() {
    let temp_dir = tempfile::TempDir::new().unwrap();
    std::env::set_var("GIDO_HOME", temp_dir.path());
    let gido_dir = temp_dir.path().join(".gido").join("muse");
    std::fs::create_dir_all(&gido_dir).unwrap();

    let store = FeedbackStore::new().await.unwrap();

    let feedback = Feedback::new("test-001".to_string(), FeedbackAction::Accept, None);
    store.save(&feedback).await.unwrap();

    let loaded = store.load_for_suggestion("test-001").await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].suggestion_id, "test-001");
}
