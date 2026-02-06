// tests/commands_quality_check.rs
//! Tests for code quality checking commands
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::Command;
use tempfile::tempdir;
use std::fs;

/// Test new hierarchical command: gido check quality
#[test]
fn test_check_quality_command() {
    let dir = tempdir().unwrap();

    // Create test file with issues
    let test_file = dir.path().join("test.rs");
    fs::write(&test_file, r#"
        fn login() {
            let password = "secret123";  // Hardcoded secret
        }
    "#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("test.rs");

    cmd.assert().success();
}

/// Test legacy quality check command still works (backward compatibility)
#[test]
#[allow(deprecated)]
fn test_legacy_quality_check_still_works() {
    let dir = tempdir().unwrap();

    // Create test file with issues
    let test_file = dir.path().join("test_legacy.rs");
    fs::write(&test_file, r#"
        fn login() {
            let password = "secret123";  // Hardcoded secret
        }
    "#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("quality")
        .arg("check")
        .arg("test_legacy.rs")
        .env("NO_COLOR", "1");  // Suppress deprecation warning colors

    cmd.assert().success();
}
