//! Phase 5 Feedback System & CLI Completion 완료 검증

use gido::muse::confidence::ConfidenceCalculator;
use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
use gido::muse::memvid_store::MuseStore;
use std::sync::atomic::{AtomicU64, Ordering};

/// Create a unique temp MuseStore for each test to avoid conflicts
fn create_temp_muse_store() -> MuseStore {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join("gido_phase5_test");
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join(&format!("test_{}_{}.muse", std::process::id(), id));
    MuseStore::create(path).unwrap()
}

/// Create a FeedbackStore backed by a unique temp MuseStore
fn create_test_feedback_store() -> FeedbackStore {
    let store = create_temp_muse_store();
    FeedbackStore::from_store(store)
}

#[tokio::test]
async fn test_phase5_feedback_workflow() {
    let store = create_test_feedback_store();

    let suggestion_id = "sug-test-workflow-001";
    let feedback = Feedback::new(
        suggestion_id.to_string(),
        FeedbackAction::Accept,
        Some("Good suggestion".to_string()),
    );
    store.save(&feedback).await.unwrap();

    let loaded = store.load_for_suggestion(suggestion_id).await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].suggestion_id, suggestion_id);
}

#[tokio::test]
async fn test_phase5_confidence_calculation() {
    let store = create_test_feedback_store();
    let suggestion_id = "sug-test-calc-001";

    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Reject,
            None,
        ))
        .await
        .unwrap();

    let stats = store.get_stats(suggestion_id).await.unwrap();
    assert_eq!(stats.total, 3);
    assert_eq!(stats.accept_count, 2);
    assert_eq!(stats.reject_count, 1);
    assert!((stats.accept_rate - 0.666).abs() < 0.01);

    let calc = ConfidenceCalculator::new();
    let feedbacks = store.load_for_suggestion(suggestion_id).await.unwrap();
    let confidence = calc.calculate(0.5, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 - 0.2 = 0.5
    assert!((confidence - 0.5).abs() < 0.001);
}

#[test]
fn test_phase5_resilience_retry() {
    use gido::muse::resilience::ResilienceStrategy;

    let mut attempts = 0;
    let result = ResilienceStrategy::retry(
        || {
            attempts += 1;
            if attempts < 2 {
                Err("fail".to_string())
            } else {
                Ok("success".to_string())
            }
        },
        3,
    );

    assert!(result.is_ok());
    assert_eq!(attempts, 2);
}

#[tokio::test]
async fn test_phase5_full_feedback_loop() {
    let store = create_test_feedback_store();
    let calc = ConfidenceCalculator::new();

    let initial_confidence = 0.5;
    let suggestion_id = "sug-test-loop-001";

    // Accept 피드백 (2회)
    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    // 신뢰도 재계산
    let feedbacks = store.load_for_suggestion(suggestion_id).await.unwrap();
    let new_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 = 0.7
    assert!((new_confidence - 0.7).abs() < 0.001);

    // 승격 확인 (임계값 0.7)
    assert!(calc.should_promote(new_confidence, 0.7));

    // Reject 피드백
    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Reject,
            None,
        ))
        .await
        .unwrap();

    // 신뢰도 재계산
    let feedbacks = store.load_for_suggestion(suggestion_id).await.unwrap();
    let final_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 - 0.2 = 0.5
    assert!((final_confidence - 0.5).abs() < 0.001);
}

#[tokio::test]
async fn test_phase5_feedback_store_operations() {
    let store = create_test_feedback_store();

    let sug_id_1 = "sug-test-store-sug1";
    let sug_id_2 = "sug-test-store-sug2";

    store
        .save(&Feedback::new(
            sug_id_1.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            sug_id_2.to_string(),
            FeedbackAction::Reject,
            Some("Not useful".to_string()),
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            sug_id_1.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    let all_feedback = store.load_all().await.unwrap();
    assert_eq!(all_feedback.len(), 3);

    let sug1_feedbacks = store.load_for_suggestion(sug_id_1).await.unwrap();
    assert_eq!(sug1_feedbacks.len(), 2);

    let sug2_feedbacks = store.load_for_suggestion(sug_id_2).await.unwrap();
    assert_eq!(sug2_feedbacks.len(), 1);

    let recent = store
        .load_recent_for_suggestion(sug_id_1, 1)
        .await
        .unwrap();
    assert_eq!(recent.len(), 1);
}

#[test]
fn test_phase5_confidence_decay() {
    let calc = ConfidenceCalculator::new();

    let feedback = Feedback::new("test".to_string(), FeedbackAction::Accept, None);
    let mut feedback_with_time = feedback;
    feedback_with_time.timestamp = chrono::Utc::now() - chrono::Duration::days(50);

    // 0.5 + 0.1 - (50 * 0.01) = 0.6 - 0.5 = 0.1
    let confidence = calc.calculate(0.5, &[feedback_with_time], chrono::Utc::now());
    assert!((confidence - 0.1).abs() < 0.01);
}

#[test]
fn test_phase5_confidence_bounds() {
    let calc = ConfidenceCalculator::new();

    // 상한 확인
    let feedbacks = vec![
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
    ];
    let confidence = calc.calculate(0.8, &feedbacks, chrono::Utc::now());
    // 0.8 + 0.4 = 1.2 → 1.0 (clamped)
    assert_eq!(confidence, 1.0);

    // 하한 확인 (시간 감쇠)
    let mut old_feedback = Feedback::new("test".to_string(), FeedbackAction::Accept, None);
    old_feedback.timestamp = chrono::Utc::now() - chrono::Duration::days(200);
    let confidence = calc.calculate(0.1, &[old_feedback], chrono::Utc::now());
    // 0.1 + 0.1 - (200 * 0.01) = 0.2 - 2.0 = -1.8 → 0.0 (clamped)
    assert_eq!(confidence, 0.0);
}

#[test]
fn test_phase5_resilient_result() {
    use gido::muse::resilience::ResilientResult;

    let ok_result = ResilientResult::Ok("value".to_string());
    assert!(ok_result.is_ok());
    assert_eq!(ok_result.unwrap(), "value");
}

#[tokio::test]
async fn test_phase5_calculate_for_suggestion() {
    let store = create_test_feedback_store();
    let calc = ConfidenceCalculator::new();

    let suggestion_id = "sug-test-calc-for-sug-001";

    store
        .save(&Feedback::new(
            suggestion_id.to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    let confidence = calc
        .calculate_for_suggestion(0.5, suggestion_id, &store)
        .await
        .unwrap();
    // 0.5 + 0.1 = 0.6
    assert!((confidence - 0.6).abs() < 0.001);
}
