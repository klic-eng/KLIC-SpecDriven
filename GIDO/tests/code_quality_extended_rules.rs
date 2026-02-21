// tests/code_quality_extended_rules.rs
use gido::code_quality::RuleChecker;

// === Security Rules ===

#[test]
fn test_check_sql_injection() {
    let checker = RuleChecker::new();

    let unsafe_code = r#"
        let query = format!("SELECT * FROM users WHERE id = {}", user_input);
    "#;
    let violations = checker.check_sql_injection(unsafe_code);
    assert!(
        !violations.is_empty(),
        "Should detect SQL injection via format!"
    );

    let safe_code = r#"
        let query = sqlx::query("SELECT * FROM users WHERE id = $1").bind(user_id);
    "#;
    let violations = checker.check_sql_injection(safe_code);
    assert!(violations.is_empty(), "Parameterized queries should pass");
}

#[test]
fn test_check_command_injection() {
    let checker = RuleChecker::new();

    let unsafe_code = r#"
        std::process::Command::new("sh").arg("-c").arg(format!("echo {}", user_input));
    "#;
    let violations = checker.check_command_injection(unsafe_code);
    assert!(!violations.is_empty(), "Should detect command injection");

    let safe_code = r#"
        std::process::Command::new("echo").arg(sanitized_input);
    "#;
    let violations = checker.check_command_injection(safe_code);
    assert!(violations.is_empty(), "Direct arg should be safe");
}

#[test]
fn test_check_xss() {
    let checker = RuleChecker::new();

    let unsafe_code = r#"
        let html = format!("<div>{}</div>", user_input);
        element.innerHTML = user_input;
    "#;
    let violations = checker.check_xss(unsafe_code);
    assert!(!violations.is_empty(), "Should detect XSS patterns");
}

// === Complexity Rules ===

#[test]
fn test_check_deep_nesting() {
    let checker = RuleChecker::new();

    let deeply_nested = r#"
fn deep() {
    if a {
        if b {
            if c {
                if d {
                    if e {
                        do_something();
                    }
                }
            }
        }
    }
}
"#;
    let violations = checker.check_deep_nesting(deeply_nested, 4);
    assert!(!violations.is_empty(), "Should detect nesting > 4 levels");

    let shallow = r#"
fn shallow() {
    if a {
        if b {
            do_something();
        }
    }
}
"#;
    let violations = checker.check_deep_nesting(shallow, 4);
    assert!(violations.is_empty(), "Nesting <= 4 should pass");
}

#[test]
fn test_check_long_function() {
    let checker = RuleChecker::new();

    // Create a function with 60 lines
    let mut long_fn = String::from("fn too_long() {\n");
    for i in 0..58 {
        long_fn.push_str(&format!("    let x{} = {};\n", i, i));
    }
    long_fn.push_str("}\n");

    let violations = checker.check_long_functions(&long_fn, 50);
    assert!(!violations.is_empty(), "Should detect functions > 50 lines");

    let short_fn = "fn short() {\n    let x = 1;\n}\n";
    let violations = checker.check_long_functions(short_fn, 50);
    assert!(violations.is_empty(), "Short functions should pass");
}

#[test]
fn test_check_too_many_params() {
    let checker = RuleChecker::new();

    let many_params = r#"
fn too_many(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> i32 {
    a + b + c + d + e + f
}
"#;
    let violations = checker.check_too_many_params(many_params, 5);
    assert!(!violations.is_empty(), "Should detect > 5 parameters");

    let ok_params = r#"
fn ok_params(a: i32, b: i32, c: i32) -> i32 {
    a + b + c
}
"#;
    let violations = checker.check_too_many_params(ok_params, 5);
    assert!(violations.is_empty(), "3 params should pass");
}

// === Style Rules ===

#[test]
fn test_check_todo_fixme() {
    let checker = RuleChecker::new();

    let code_with_todo = r#"
fn incomplete() {
    // TODO: implement this
    // FIXME: this is broken
    // HACK: temporary workaround
}
"#;
    let violations = checker.check_todo_fixme(code_with_todo);
    assert_eq!(violations.len(), 3, "Should detect TODO, FIXME, and HACK");

    let clean_code = r#"
fn complete() {
    let result = compute();
    result
}
"#;
    let violations = checker.check_todo_fixme(clean_code);
    assert!(violations.is_empty(), "Clean code should pass");
}

#[test]
fn test_check_console_log() {
    let checker = RuleChecker::new();

    let code_with_logs = r#"
function debug() {
    console.log("debug info");
    console.error("error");
    println!("debug: {}", value);
}
"#;
    let violations = checker.check_console_log(code_with_logs);
    assert!(
        violations.len() >= 2,
        "Should detect console.log and println! debug"
    );
}
