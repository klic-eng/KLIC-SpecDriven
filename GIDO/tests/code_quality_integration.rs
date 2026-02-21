// tests/code_quality_integration.rs
//! Integration tests for the complete code_quality module.
//! Verifies that RuleChecker.check_all() correctly detects multiple
//! violation types in a realistic code sample.

use gido::code_quality::{RuleChecker, RuleSeverity};

#[test]
fn test_check_all_detects_multiple_violations() {
    let checker = RuleChecker::new();

    let code = r#"
fn too_many(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> i32 {
    let password = "hunter2";
    let query = format!("SELECT * FROM users WHERE id = {}", a);
    // TODO: remove this hack
    console.log("debugging");
    if a > 0 {
        if b > 0 {
            if c > 0 {
                if d > 0 {
                    if e > 0 {
                        return f;
                    }
                }
            }
        }
    }
    a + b + c + d + e + f
}
"#;

    let violations = checker.check_all(code, 10, 4, 50, 5);

    // Should detect at least: secret, SQL injection, too many params, TODO, console.log, deep nesting
    assert!(
        violations.len() >= 5,
        "Expected >= 5 violations, got {}",
        violations.len()
    );

    let rule_ids: Vec<&str> = violations.iter().map(|v| v.rule_id.as_str()).collect();

    assert!(
        rule_ids.contains(&"no-hardcoded-secrets"),
        "Should detect secret"
    );
    assert!(
        rule_ids.contains(&"no-sql-injection"),
        "Should detect SQL injection"
    );
    assert!(
        rule_ids.contains(&"max-params"),
        "Should detect too many params"
    );
    assert!(rule_ids.contains(&"no-todo-fixme"), "Should detect TODO");
    assert!(
        rule_ids.contains(&"max-nesting-depth"),
        "Should detect deep nesting"
    );
}

#[test]
fn test_clean_code_has_no_violations() {
    let checker = RuleChecker::new();

    let clean_code = r#"
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}
"#;

    let violations = checker.check_all(clean_code, 10, 4, 50, 5);
    assert!(
        violations.is_empty(),
        "Clean code should have no violations, got: {:?}",
        violations
    );
}

#[test]
fn test_severity_ordering() {
    let checker = RuleChecker::new();

    let code = r#"
fn bad_code() {
    let api_key = "sk-1234567890abcdef";
    let query = format!("DELETE FROM users WHERE id = {}", user_id);
    // TODO: fix this later
}
"#;

    let violations = checker.check_all(code, 10, 4, 50, 5);

    let critical_count = violations
        .iter()
        .filter(|v| v.severity == RuleSeverity::Critical)
        .count();

    let low_count = violations
        .iter()
        .filter(|v| v.severity == RuleSeverity::Low)
        .count();

    assert!(
        critical_count >= 2,
        "Should have at least 2 critical violations (secret + SQL injection)"
    );
    assert!(
        low_count >= 1,
        "Should have at least 1 low violation (TODO)"
    );
}

#[test]
fn test_check_all_with_typescript_code() {
    let checker = RuleChecker::new();

    let ts_code = r#"
function fetchUser(id: string, name: string, email: string, role: string, dept: string, level: string): Promise<User> {
    const token = "ghp_abc123def456";
    element.innerHTML = userInput;
    console.log("fetching user");
    // FIXME: handle errors
    return fetch(`/api/users/${id}`);
}
"#;

    let violations = checker.check_all(ts_code, 10, 4, 50, 5);

    let rule_ids: Vec<&str> = violations.iter().map(|v| v.rule_id.as_str()).collect();

    assert!(
        rule_ids.contains(&"no-hardcoded-secrets"),
        "Should detect token secret"
    );
    assert!(rule_ids.contains(&"no-xss"), "Should detect innerHTML XSS");
    assert!(
        rule_ids.contains(&"max-params"),
        "Should detect too many params"
    );
    assert!(rule_ids.contains(&"no-todo-fixme"), "Should detect FIXME");
    assert!(
        rule_ids.contains(&"no-console-log"),
        "Should detect console.log"
    );
}

#[test]
fn test_rule_registry_with_all_rule_types() {
    use gido::code_quality::{Rule, RuleCategory, RuleRegistry};

    let mut registry = RuleRegistry::new();

    let security_rules = vec![
        (
            "no-hardcoded-secrets",
            "No Hardcoded Secrets",
            RuleSeverity::Critical,
            RuleCategory::Security,
        ),
        (
            "no-sql-injection",
            "No SQL Injection",
            RuleSeverity::Critical,
            RuleCategory::Security,
        ),
        (
            "no-command-injection",
            "No Command Injection",
            RuleSeverity::Critical,
            RuleCategory::Security,
        ),
        (
            "no-xss",
            "No XSS",
            RuleSeverity::Critical,
            RuleCategory::Security,
        ),
    ];

    let complexity_rules = vec![
        (
            "max-complexity",
            "Max Complexity",
            RuleSeverity::Medium,
            RuleCategory::Complexity,
        ),
        (
            "max-nesting-depth",
            "Max Nesting Depth",
            RuleSeverity::High,
            RuleCategory::Complexity,
        ),
        (
            "max-function-length",
            "Max Function Length",
            RuleSeverity::High,
            RuleCategory::Complexity,
        ),
        (
            "max-params",
            "Max Parameters",
            RuleSeverity::Medium,
            RuleCategory::Complexity,
        ),
    ];

    let style_rules = vec![
        (
            "no-todo-fixme",
            "No TODO/FIXME",
            RuleSeverity::Low,
            RuleCategory::Style,
        ),
        (
            "no-console-log",
            "No Console Log",
            RuleSeverity::Low,
            RuleCategory::Style,
        ),
    ];

    for (id, name, severity, category) in security_rules
        .iter()
        .chain(complexity_rules.iter())
        .chain(style_rules.iter())
    {
        registry.register(Rule {
            id: id.to_string(),
            name: name.to_string(),
            description: format!("{} rule", name),
            severity: *severity,
            category: *category,
            enabled: true,
        });
    }

    assert_eq!(registry.count(), 10, "Should have 10 rules registered");
    assert_eq!(
        registry.get_enabled().len(),
        10,
        "All 10 rules should be enabled"
    );

    assert!(registry.contains("no-sql-injection"));
    assert!(registry.contains("max-nesting-depth"));
    assert!(registry.contains("no-console-log"));
}
