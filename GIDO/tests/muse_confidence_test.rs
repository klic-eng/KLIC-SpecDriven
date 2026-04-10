//! Confidence Calculator tests

use chrono::{Duration, Utc};
use gido::muse::confidence::ConfidenceCalculator;
use gido::muse::feedback::{Feedback, FeedbackAction};

#[test]
fn test_calculate_with_no_feedback() {
    let calc = ConfidenceCalculator::new();

    let confidence = calc.calculate(
        0.5, // initial
        &[], // no feedback
        Utc::now(),
    );

    assert_eq!(confidence, 0.5);
}

#[test]
fn test_calculate_with_accepts() {
    let calc = ConfidenceCalculator::new();

    let feedbacks = vec![
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
    ];

    let confidence = calc.calculate(0.5, &feedbacks, Utc::now());
    assert_eq!(confidence, 0.7); // 0.5 + 0.1 + 0.1
}

#[test]
fn test_calculate_with_mixed_feedback() {
    let calc = ConfidenceCalculator::new();

    let feedbacks = vec![
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Reject, None),
    ];

    let confidence = calc.calculate(0.5, &feedbacks, Utc::now());
    // 0.5 + 0.1 - 0.2 = 0.4 (using approximate comparison for floating point)
    assert!((confidence - 0.4).abs() < 0.001);
}

#[test]
fn test_time_decay() {
    let calc = ConfidenceCalculator::new();

    let old_feedback = Feedback::new("test".to_string(), FeedbackAction::Accept, None);

    // 타임스탬프를 100일 전로 설정
    let mut feedback_with_time = old_feedback.clone();
    feedback_with_time.timestamp = Utc::now() - Duration::days(100);

    let confidence = calc.calculate(0.8, &[feedback_with_time], Utc::now());
    // 0.8 + 0.1(accept) - 1.0(decay) = -0.1 → 0.0 (min bound)
    assert_eq!(confidence, 0.0);
}

#[test]
fn test_decay_rate() {
    let calc = ConfidenceCalculator::new();

    // 기본 감쇠율 확인 (0.01/일)
    assert_eq!(calc.decay_rate(), 0.01);
}

#[tokio::test]
async fn test_calculate_for_suggestion() {
    // Set up GIDO_HOME environment variable to use temp directory
    let temp_dir = tempfile::TempDir::new().unwrap();
    std::env::set_var("GIDO_HOME", temp_dir.path());
    let gido_dir = temp_dir.path().join(".gido").join("muse");
    std::fs::create_dir_all(&gido_dir).unwrap();

    // Create feedback store and save feedback
    let feedback_store = gido::muse::feedback::FeedbackStore::new().await.unwrap();
    feedback_store
        .save(&Feedback::new(
            "test".to_string(),
            FeedbackAction::Accept,
            None,
        ))
        .await
        .unwrap();

    // Calculate confidence
    let calc = ConfidenceCalculator::new();
    let confidence = calc
        .calculate_for_suggestion(0.5, "test", &feedback_store)
        .await
        .unwrap();

    // 0.5 + 0.1 = 0.6
    assert_eq!(confidence, 0.6);
}

#[test]
fn test_should_promote() {
    let calc = ConfidenceCalculator::new();

    assert!(calc.should_promote(0.8, 0.7)); // 0.8 >= 0.7
    assert!(!calc.should_promote(0.6, 0.7)); // 0.6 < 0.7
}

#[test]
fn test_should_discard() {
    let calc = ConfidenceCalculator::new();

    assert!(calc.should_discard(0.2, 0.3)); // 0.2 < 0.3
    assert!(!calc.should_discard(0.5, 0.3)); // 0.5 >= 0.3
}

#[test]
fn test_with_decay_rate() {
    let calc = ConfidenceCalculator::new().with_decay_rate(0.02);

    assert_eq!(calc.decay_rate(), 0.02);
}
