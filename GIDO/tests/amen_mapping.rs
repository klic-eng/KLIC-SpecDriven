// tests/amen_mapping.rs
//! Tests for code generation and mapping updates
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use tempfile::tempdir;

/// Test new hierarchical command: gido code create
/// NOTE: This command has been migrated to Claude Code Skills (/gido:code:create)
/// The CLI command now shows a deprecation message and returns success.
#[test]
fn test_code_create_deprecation_message() {
    let dir = tempdir().unwrap();

    // Create spec with GIDO standard format (G-SFR-XXX-XXX)
    let spec_dir = dir.path().join(".gido/specs/test-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"
---
spec_id: "test-spec"
tier: "mvp"
---

### G-SFR-TEST-001: User Authentication Service (MUST)

WHEN user submits credentials, THE SYSTEM SHALL authenticate the user.

This requirement includes model data, service logic, and API handler for requests.
"#,
    )
    .unwrap();

    // Initialize mapping
    fs::create_dir_all(dir.path().join(".gido/mappings")).unwrap();
    fs::write(dir.path().join(".gido/mappings/requirements.toml"), "").unwrap();

    let mut cmd = cargo_bin_cmd!("gido");
    cmd.current_dir(dir.path())
        .arg("code")
        .arg("create")
        .arg("test-spec");

    // Should succeed with deprecation message (command migrated to Claude Code Skills)
    let output = cmd.assert().success();
    let stdout = String::from_utf8_lossy(&output.get_output().stderr);

    // Verify deprecation message is shown
    assert!(
        stdout.contains("DEPRECATED") || stdout.contains("/gido:code:create"),
        "Should show deprecation message pointing to Claude Code Skill"
    );
}
