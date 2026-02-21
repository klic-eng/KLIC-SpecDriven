// tests/code_quality_rules.rs
use gido::code_quality::{Rule, RuleCategory, RuleChecker, RuleRegistry, RuleSeverity};

#[test]
fn test_rule_registry_registration() {
    let mut registry = RuleRegistry::new();
    let rule = Rule {
        id: "no-hardcoded-secrets".to_string(),
        name: "No Hardcoded Secrets".to_string(),
        description: "Secrets must not be hardcoded".to_string(),
        severity: RuleSeverity::Critical,
        category: RuleCategory::Security,
        enabled: true,
    };

    registry.register(rule);
    assert_eq!(registry.count(), 1);
    assert!(registry.contains("no-hardcoded-secrets"));
}

#[test]
fn test_rule_checker_secrets() {
    let checker = RuleChecker::new();
    let code = r#"
        fn login() {
            let password = "secret123";  // Should fail
        }
    "#;

    let violations = checker.check_secrets(code);
    assert!(!violations.is_empty());
}
