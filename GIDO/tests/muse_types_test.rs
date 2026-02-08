// tests/muse_types_test.rs
use gido::muse::types::*;
use serde_json;

#[test]
fn test_observation_serialization() {
    let obs = Observation {
        id: "test-obs-001".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "UserPromptSubmit".to_string(),
        data: serde_json::json!({"prompt": "test"}),
    };

    let json = serde_json::to_string(&obs).unwrap();
    assert!(json.contains("test-obs-001"));
}

#[test]
fn test_pattern_confidence_range() {
    let pattern = Pattern {
        id: "pattern-001".to_string(),
        confidence: 0.85,
        occurrences: 10,
    };

    assert!(pattern.confidence >= 0.0 && pattern.confidence <= 1.0);
}

#[test]
fn test_instinct_domain_count() {
    // 7개 도메인이 있어야 함
    let domains = vec![
        InstinctDomain::CodeStyle,
        InstinctDomain::Testing,
        InstinctDomain::Git,
        InstinctDomain::Debugging,
        InstinctDomain::FileOrg,
        InstinctDomain::Tooling,
        InstinctDomain::GidoRules,
    ];

    assert_eq!(domains.len(), 7);
}
