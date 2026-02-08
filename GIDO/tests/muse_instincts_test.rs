//! Instinct management tests

use gido::muse::instincts::{Instinct, InstinctSource, InstinctStore};
use tempfile::TempDir;

#[test]
fn test_instinct_creation() {
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "Write tests first".to_string(),
        0.8
    );

    assert_eq!(instinct.id, "test-001");
    assert_eq!(instinct.domain, "testing");
    assert_eq!(instinct.confidence, 0.8);
}

#[test]
fn test_instinct_promotion_threshold() {
    let instinct = Instinct::new(
        "test-002".to_string(),
        "code-style".to_string(),
        "Use functional patterns".to_string(),
        0.75
    );

    // 0.7 이상이면 승격 가능
    assert!(instinct.can_promote(0.7));
}

#[test]
fn test_instinct_serialization() {
    let instinct = Instinct::new(
        "test-003".to_string(),
        "debugging".to_string(),
        "Use print debugging".to_string(),
        0.6
    );

    let json = instinct.to_json().unwrap();
    assert!(json.contains("debugging"));
}
