// tests/commands_quality_spec.rs
//! Tests for code quality checking commands
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use std::fs;

/// Test new hierarchical command: gido check quality
#[test]
fn test_check_quality_with_violations() {
    let dir = tempdir().unwrap();

    // Create source file with violations
    let src_dir = dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(src_dir.join("auth.rs"), r#"
fn login() {
    let password = "hunter2";
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("src/auth.rs");

    // Should detect hardcoded secret
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("no-hardcoded-secrets"));
}

/// Test new hierarchical command: gido check quality (clean code)
#[test]
fn test_check_quality_clean_code() {
    let dir = tempdir().unwrap();

    // Create clean source file
    let src_dir = dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(src_dir.join("utils.rs"), r#"
fn helper(x: i32) -> i32 {
    x + 1
}
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("src/utils.rs");

    // Should pass without issues
    cmd.assert().success();
}
