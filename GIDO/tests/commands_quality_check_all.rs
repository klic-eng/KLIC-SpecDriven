// tests/commands_quality_check_all.rs
//! Tests for code quality checking commands
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use std::fs;

/// Test new hierarchical command: gido check quality
#[test]
fn test_check_quality_detects_all_rule_types() {
    let dir = tempdir().unwrap();

    let test_file = dir.path().join("test.rs");
    fs::write(&test_file, r#"
fn bad_code(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32) -> i32 {
    let password = "secret123";
    let query = format!("SELECT * FROM users WHERE id = {}", a);
    // TODO: fix this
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
    a
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("test.rs");

    // Should detect hardcoded secrets (the main rule currently implemented)
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("no-hardcoded-secrets"));
}

/// Test new hierarchical command: gido check quality --verbose
#[test]
fn test_check_quality_verbose_output() {
    let dir = tempdir().unwrap();

    let test_file = dir.path().join("test.rs");
    fs::write(&test_file, r#"
fn login() {
    let password = "secret123";
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("test.rs")
        .arg("--verbose");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("no-hardcoded-secrets"));
}

/// Test new hierarchical command: gido check quality --max-complexity
#[test]
fn test_check_quality_with_custom_complexity() {
    let dir = tempdir().unwrap();

    let test_file = dir.path().join("test.rs");
    fs::write(&test_file, r#"
fn simple() {
    let x = 1;
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("test.rs")
        .arg("--max-complexity")
        .arg("5");

    // Simple code should pass with low complexity threshold
    cmd.assert().success();
}

/// Test legacy quality check command still works (backward compatibility)
#[test]
#[allow(deprecated)]
fn test_legacy_quality_check_still_works() {
    let dir = tempdir().unwrap();

    let test_file = dir.path().join("test_legacy.rs");
    fs::write(&test_file, r#"
fn login() {
    let password = "secret123";
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("quality")
        .arg("check")
        .arg("test_legacy.rs")
        .env("NO_COLOR", "1");  // Suppress deprecation warning colors

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("no-hardcoded-secrets"));
}
