// tests/commands_quality_spec.rs
#![allow(deprecated)]

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_quality_check_with_violations() {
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
        .arg("quality")
        .arg("check")
        .arg("src/auth.rs");

    // Should detect hardcoded secret
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("no-hardcoded-secrets"));
}

#[test]
fn test_quality_check_clean_code() {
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
        .arg("quality")
        .arg("check")
        .arg("src/utils.rs");

    // Should pass without issues
    cmd.assert().success();
}
