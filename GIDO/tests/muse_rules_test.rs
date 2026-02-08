// tests/muse_rules_test.rs
use gido::muse::rules::{Rule, RuleManager, RulePriority};

#[test]
fn test_rule_creation() {
    let rule = Rule {
        id: "rule-001".to_string(),
        name: "TDD First Rule".to_string(),
        description: "Always write tests first".to_string(),
        priority: RulePriority::Critical,
        category: "testing".to_string(),
    };

    assert_eq!(rule.id, "rule-001");
    assert!(matches!(rule.priority, RulePriority::Critical));
}

#[test]
fn test_rule_manager_add_and_get() {
    let mut manager = RuleManager::new();

    let rule = Rule {
        id: "tdd-001".to_string(),
        name: "TDD Rule".to_string(),
        description: "Write tests first".to_string(),
        priority: RulePriority::High,
        category: "testing".to_string(),
    };

    manager.add(rule).unwrap();
    let retrieved = manager.get("tdd-001").unwrap();
    assert_eq!(retrieved.id, "tdd-001");
}
