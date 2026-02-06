// tests/web_quality_api_extended.rs
//! Verify extended quality API compiles and type-checks.
//! Full API tests require a running server; this validates the handler signatures.

use gido::code_quality::RuleChecker;

#[test]
fn test_check_all_powers_api() {
    // Verify check_all returns violations that can be serialized to JSON
    let checker = RuleChecker::new();
    let code = r#"
fn bad() {
    let password = "secret";
    let query = format!("SELECT * FROM users WHERE id = {}", id);
}
"#;
    let violations = checker.check_all(code, 10, 4, 50, 5);

    // Should produce serializable violations
    let json = serde_json::to_string(&violations).unwrap();
    assert!(json.contains("no-hardcoded-secrets"));
    assert!(json.contains("no-sql-injection"));
}

#[test]
fn test_violation_json_structure() {
    let checker = RuleChecker::new();
    let code = r#"let password = "secret123";"#;
    let violations = checker.check_all(code, 10, 4, 50, 5);

    let json_value: serde_json::Value = serde_json::to_value(&violations).unwrap();
    let arr = json_value.as_array().unwrap();

    for v in arr {
        assert!(v.get("rule_id").is_some());
        assert!(v.get("line").is_some());
        assert!(v.get("message").is_some());
        assert!(v.get("severity").is_some());
    }
}
