//! Phase 0 완료 검증 통합 테스트

use gido::muse::types::*;
use gido::hooks::types::*;

#[test]
fn test_phase0_all_modules_compile() {
    // 이 테스트가 컴파일되면 모든 모듈이 정상적으로 연결됨
    let obs = Observation {
        id: "integration-test".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "IntegrationTest".to_string(),
        data: serde_json::json!({}),
    };

    assert_eq!(obs.event_type, "IntegrationTest");
}

#[test]
fn test_phase0_all_hooks_types_available() {
    let hook = Hook {
        id: "test-hook".to_string(),
        name: "Test Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'test'".to_string(),
    };

    assert!(matches!(hook.matcher, Matcher::Always));
}

#[test]
fn test_phase0_serde_roundtrip() {
    let obs = Observation {
        id: "serde-test".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "SerdeTest".to_string(),
        data: serde_json::json!({"key": "value"}),
    };

    let json = serde_json::to_string(&obs).unwrap();
    let deserialized: Observation = serde_json::from_str(&json).unwrap();

    assert_eq!(obs.id, deserialized.id);
}
