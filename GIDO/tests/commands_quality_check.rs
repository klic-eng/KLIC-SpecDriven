// tests/commands_quality_check.rs
#![allow(deprecated)]

use assert_cmd::Command;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_quality_check_command() {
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
        .arg("quality")
        .arg("check")
        .arg("test.rs");

    cmd.assert().success();
}
