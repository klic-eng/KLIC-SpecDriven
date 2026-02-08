//! Generators module scaffold tests

use gido::muse::generators::{Generator, Suggestion, SuggestionType};

#[test]
fn test_generator_trait_defined() {
    // Generator trait가 존재하는지 확인
    assert!(true);
}

#[test]
fn test_suggestion_types() {
    let skill = Suggestion {
        id: "sug-001".to_string(),
        suggestion_type: SuggestionType::Skill,
        title: "TDD Workflow".to_string(),
        content: "Write tests first".to_string(),
        confidence: 0.85,
        source_pattern_id: None,
        created_at: chrono::Utc::now(),
    };

    assert!(matches!(skill.suggestion_type, SuggestionType::Skill));
    assert_eq!(skill.confidence, 0.85);
}

#[test]
fn test_suggestion_new() {
    let suggestion = Suggestion::new(
        SuggestionType::Rule,
        "Test Rule".to_string(),
        "Rule content".to_string(),
        0.9,
        Some("pattern-001".to_string()),
    );

    assert!(matches!(suggestion.suggestion_type, SuggestionType::Rule));
    assert!(suggestion.id.starts_with("sug-"));
    assert_eq!(suggestion.title, "Test Rule");
}

#[test]
fn test_suggestion_to_json() {
    let suggestion = Suggestion::new(
        SuggestionType::Hook,
        "Test Hook".to_string(),
        "Hook content".to_string(),
        0.7,
        None,
    );

    let json = suggestion.to_json().unwrap();
    assert!(json.contains("\"suggestion_type\":\"Hook\""));
    assert!(json.contains("Test Hook"));
}
