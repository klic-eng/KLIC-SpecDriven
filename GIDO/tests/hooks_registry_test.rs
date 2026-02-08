// tests/hooks/registry_test.rs
use gido::hooks::{Hook, Matcher, types::HookEvent};
use std::sync::Arc;

#[tokio::test]
async fn test_register_hook() {
    let registry = gido::hooks::registry::HookRegistry::new();

    let hook = Hook {
        id: "test-hook-001".to_string(),
        name: "Test Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'test'".to_string(),
    };

    registry.register(hook).await.unwrap();
    assert_eq!(registry.count_async().await, 1);
}

#[tokio::test]
async fn test_get_hook_by_id() {
    let registry = gido::hooks::registry::HookRegistry::new();

    let hook = Hook {
        id: "find-me".to_string(),
        name: "Findable Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'found'".to_string(),
    };

    registry.register(hook.clone()).await.unwrap();
    let found = registry.get("find-me").await.unwrap();

    assert_eq!(found.id, "find-me");
}

#[tokio::test]
async fn test_list_all_hooks() {
    let registry = gido::hooks::registry::HookRegistry::new();

    for i in 0..3 {
        let hook = Hook {
            id: format!("hook-{}", i),
            name: format!("Hook {}", i),
            matcher: Matcher::Always,
            script: "echo 'test'".to_string(),
        };
        registry.register(hook).await.unwrap();
    }

    let hooks = registry.list().await;
    assert_eq!(hooks.len(), 3);
}
