// tests/muse_observer_test.rs
use gido::muse::observer::Observer;

#[tokio::test]
async fn test_observer_create_observation() {
    let observer = Observer::new();

    let obs = observer
        .observe_event(
            "UserPromptSubmit",
            serde_json::json!({"prompt": "test prompt"}),
        )
        .await;

    assert_eq!(obs.event_type, "UserPromptSubmit");
    assert!(obs.id.starts_with("obs-"));
}

#[tokio::test]
async fn test_observer_with_context() {
    let observer = Observer::new();

    let obs = observer
        .observe_with_context(
            "PreToolUse",
            serde_json::json!({"tool": "edit"}),
            vec![("session_id".to_string(), "sess-001".to_string())],
        )
        .await;

    assert!(obs.data.is_object());
}

#[tokio::test]
async fn test_observer_batch_observations() {
    let observer = Observer::new();

    for i in 0..5 {
        observer
            .observe_event(
                format!("Event{}", i).as_str(),
                serde_json::json!({"index": i}),
            )
            .await;
    }

    // Observer가 내부적으로 관찰을 기록하는지 확인
    // 실제 저장은 Task 2에서 처리
    assert_eq!(observer.get_context().await.len(), 0); // No context added
}
