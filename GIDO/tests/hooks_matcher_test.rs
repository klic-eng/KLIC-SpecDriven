// tests/hooks_matcher_test.rs
use gido::hooks::types::Matcher;

#[test]
fn test_regex_matcher_basic() {
    let matcher = Matcher::Regex {
        pattern: "^test.*prompt".to_string(),
    };

    assert!(matcher.matches("test prompt here"));
    assert!(!matcher.matches("no match"));
}

#[test]
fn test_regex_matcher_with_wildcard() {
    let matcher = Matcher::Regex {
        pattern: "UserPrompt.*".to_string(),
    };

    assert!(matcher.matches("UserPromptSubmit"));
    assert!(matcher.matches("UserPromptEdit"));
}

#[test]
fn test_event_equals_matcher() {
    let matcher = Matcher::EventEquals {
        event: "UserPromptSubmit".to_string(),
    };

    assert!(matcher.matches("UserPromptSubmit"));
    assert!(!matcher.matches("PostToolUse"));
}

#[test]
fn test_always_matcher() {
    let matcher = Matcher::Always;
    assert!(matcher.matches("anything"));
    assert!(matcher.matches(""));
}
