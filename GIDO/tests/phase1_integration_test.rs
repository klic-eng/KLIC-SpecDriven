//! Phase 1 완료 검증 통합 테스트

use gido::hooks::{Hook, Matcher, registry::HookRegistry, runner::HookRunner, script::ScriptExecutor};
use gido::hooks::types::HookEvent;

#[tokio::test]
async fn test_phase1_full_hook_workflow() {
    // 1. Registry에 훅 등록
    let registry = HookRegistry::new();
    let hook = Hook {
        id: "integration-hook".to_string(),
        name: "Integration Test Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'integration test passed'".to_string(),
    };

    registry.register(hook.clone()).await.unwrap();

    // 2. 훅 조회
    let retrieved = registry.get("integration-hook").await.unwrap();
    assert_eq!(retrieved.id, "integration-hook");

    // 3. 훅 실행
    let runner = HookRunner::new();
    let event = HookEvent::Stop {
        timestamp: chrono::Utc::now(),
    };

    let result = runner.run(&hook, &event).await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("integration test passed"));
}

#[tokio::test]
async fn test_phase1_script_executor_integration() {
    let executor = ScriptExecutor::new();
    let result = executor.execute("echo 'phase1 test'").await.unwrap();

    assert!(result.success);
    assert!(result.stdout.contains("phase1 test"));
}

#[tokio::test]
async fn test_phase1_multiple_hooks_registry() {
    let registry = HookRegistry::new();

    for i in 0..5 {
        let hook = Hook {
            id: format!("hook-{}", i),
            name: format!("Hook {}", i),
            matcher: Matcher::Always,
            script: format!("echo 'hook {}'", i),
        };
        registry.register(hook).await.unwrap();
    }

    let hooks = registry.list().await;
    assert_eq!(hooks.len(), 5);
}

#[test]
fn test_phase1_regex_matcher_advanced() {
    let matcher = Matcher::Regex {
        pattern: "^User.*Submit$".to_string(),
    };

    assert!(matcher.matches("UserPromptSubmit"));
    assert!(matcher.matches("UserEditSubmit"));
    assert!(!matcher.matches("UserPrompt"));
}
