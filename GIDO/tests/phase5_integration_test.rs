//! Phase 5 Feedback System & CLI Completion 완료 검증

use gido::muse::confidence::ConfidenceCalculator;
use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
use std::path::PathBuf;
use tempfile::TempDir;

#[tokio::test]
async fn test_phase5_feedback_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);

    // 피드백 저장
    let feedback = Feedback::new(
        "sug-001".to_string(),
        FeedbackAction::Accept,
        Some("Good suggestion".to_string()),
    );
    store.save(&feedback).await.unwrap();

    // 피드백 로드
    let loaded = store.load_for_suggestion("sug-001").await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].suggestion_id, "sug-001");
}

#[tokio::test]
async fn test_phase5_confidence_calculation() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);

    // 피드백 저장
    store
        .save(&Feedback::new(
            "test".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            "test".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            "test".to_string(),
            FeedbackAction::Reject,
            None,
        ))
        .await
        .unwrap();

    // 피드백 로드 및 통계
    let stats = store.get_stats("test").await.unwrap();

    assert_eq!(stats.total, 3);
    assert_eq!(stats.accept_count, 2);
    assert_eq!(stats.reject_count, 1);
    assert!((stats.accept_rate - 0.666).abs() < 0.01);

    // 신뢰도 계산
    let calc = ConfidenceCalculator::new();
    let feedbacks = store.load_for_suggestion("test").await.unwrap();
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
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);
    let calc = ConfidenceCalculator::new();

    // 1. 초기 신뢰도 0.5
    let initial_confidence = 0.5;

    // 2. Accept 피드백 (2회)
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    // 3. 신뢰도 재계산
    let feedbacks = store.load_for_suggestion("sug-001").await.unwrap();
    let new_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 = 0.7
    assert_eq!(new_confidence, 0.7);

    // 4. 승격 확인 (임계값 0.7)
    assert!(calc.should_promote(new_confidence, 0.7));

    // 5. Reject 피드백
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Reject,
            None,
        ))
        .await
        .unwrap();

    // 6. 신뢰도 재계산
    let feedbacks = store.load_for_suggestion("sug-001").await.unwrap();
    let final_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 - 0.2 = 0.5
    assert!((final_confidence - 0.5).abs() < 0.001);
}

#[tokio::test]
async fn test_phase5_feedback_store_operations() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);

    // 다중 피드백 저장
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            "sug-002".to_string(),
            FeedbackAction::Reject,
            Some("Not useful".to_string()),
        ))
        .await
        .unwrap();
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    // 전체 로드
    let all_feedback = store.load_all().await.unwrap();
    assert_eq!(all_feedback.len(), 3);

    // 필터링 로드
    let sug001_feedbacks = store.load_for_suggestion("sug-001").await.unwrap();
    assert_eq!(sug001_feedbacks.len(), 2);

    let sug002_feedbacks = store.load_for_suggestion("sug-002").await.unwrap();
    assert_eq!(sug002_feedbacks.len(), 1);

    // 최근 N개
    let recent = store
        .load_recent_for_suggestion("sug-001", 1)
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
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);
    let calc = ConfidenceCalculator::new();

    // 피드백 저장
    store
        .save(&Feedback::new(
            "sug-001".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    // 제안별 신뢰도 계산
    let confidence = calc
        .calculate_for_suggestion(0.5, "sug-001", &store)
        .await
        .unwrap();
    assert_eq!(confidence, 0.6);
}
