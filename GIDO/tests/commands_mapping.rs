// tests/commands_mapping.rs
//! Tests for spec-code mapping commands
//! Note: `gido mapping` moved to `gido analyze mapping`

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_mapping_add_command() {
    let dir = tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".gido/specs/test-spec")).unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .arg("analyze")
        .arg("mapping")
        .arg("add")
        .arg("G-SFR-AUTH-001")
        .arg("src/auth/login.rs");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Added mapping"));

    // Verify mapping file was created
    let mapping_file = dir.path().join(".gido/mappings/requirements.toml");
    assert!(mapping_file.exists());
}

#[test]
fn test_mapping_list_command() {
    let dir = tempdir().unwrap();

    // Create a mapping file
    let mapping_path = dir.path().join(".gido/mappings/requirements.toml");
    fs::create_dir_all(mapping_path.parent().unwrap()).unwrap();
    fs::write(
        &mapping_path,
        r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
"#,
    )
    .unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .arg("analyze")
        .arg("mapping")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("G-SFR-AUTH-001"));
}
