// tests/commands_quality_check.rs
//! Tests for code quality checking commands
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use tempfile::tempdir;

/// Test new hierarchical command: gido check quality
#[test]
fn test_check_quality_command() {
    let dir = tempdir().unwrap();

    // Create test file with issues
    let test_file = dir.path().join("test.rs");
    fs::write(
        &test_file,
        r#"
        fn login() {
            let password = "secret123";  // Hardcoded secret
        }
    "#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .arg("check")
        .arg("quality")
        .arg("test.rs");

    cmd.assert().success();
}
