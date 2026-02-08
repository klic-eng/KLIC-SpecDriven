// tests/hooks_runner_test.rs
use gido::hooks::{Hook, Matcher, runner::HookRunner, types::HookEvent};
use std::time::Duration;
use tokio::time::timeout;

#[tokio::test]
async fn test_run_hook_with_always_matcher() {
    let runner = HookRunner::new();
    let hook = Hook {
        id: "test-hook".to_string(),
        name: "Test Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'ran hook'".to_string(),
    };

    let event = HookEvent::Stop {
        timestamp: chrono::Utc::now(),
    };

    let result = runner.run(&hook, &event).await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("ran hook"));
}

#[tokio::test]
async fn test_run_hook_with_script_timeout() {
    let runner = HookRunner::new();
    let hook = Hook {
        id: "slow-hook".to_string(),
        name: "Slow Hook".to_string(),
        matcher: Matcher::Always,
        script: "sleep 10".to_string(),
    };

    let event = HookEvent::Stop {
        timestamp: chrono::Utc::now(),
    };

    // 1초 타임아웃
    let result = timeout(Duration::from_secs(1), runner.run(&hook, &event)).await;

    assert!(result.is_err()); // 타임아웃
}

#[tokio::test]
async fn test_run_hook_with_non_matching_matcher() {
    let runner = HookRunner::new();
    let hook = Hook {
        id: "conditional-hook".to_string(),
        name: "Conditional Hook".to_string(),
        matcher: Matcher::EventEquals {
            event: "UserPromptSubmit".to_string(),
        },
        script: "echo 'should not run'".to_string(),
    };

    let event = HookEvent::Stop {
        timestamp: chrono::Utc::now(),
    };

    // Matcher가 맞지 않으면 실행하지 않음
    let result = runner.run(&hook, &event).await;
    assert!(result.is_err()); // "Hook matcher does not match event"
}
