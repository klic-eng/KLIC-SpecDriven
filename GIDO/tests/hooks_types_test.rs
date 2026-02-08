// tests/hooks_types_test.rs
use gido::hooks::types::*;

#[test]
fn test_hook_event_creation() {
    let event = HookEvent::UserPromptSubmit {
        timestamp: chrono::Utc::now(),
        prompt: "test prompt".to_string(),
    };

    assert!(matches!(event, HookEvent::UserPromptSubmit { .. }));
}

#[test]
fn test_matcher_regex_evaluation() {
    let matcher = Matcher::Regex {
        pattern: "test".to_string(),
    };

    assert!(matcher.matches("test prompt example"));
    assert!(!matcher.matches("no match here"));
}
