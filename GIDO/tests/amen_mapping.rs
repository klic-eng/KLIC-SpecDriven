// tests/amen_mapping.rs
//! Tests for code generation and mapping updates
//! Tests both new hierarchical commands and legacy command compatibility

use assert_cmd::Command;
use tempfile::tempdir;
use std::fs;

/// Test new hierarchical command: gido code create
#[test]
fn test_code_create_updates_mapping() {
    let dir = tempdir().unwrap();

    // Create spec with GIDO standard format (G-SFR-XXX-XXX)
    let spec_dir = dir.path().join(".gido/specs/test-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(spec_dir.join("requirements.md"), r#"
---
spec_id: "test-spec"
tier: "mvp"
---

### G-SFR-TEST-001: User Authentication Service (MUST)

WHEN user submits credentials, THE SYSTEM SHALL authenticate the user.

This requirement includes model data, service logic, and API handler for requests.
"#).unwrap();

    // Initialize mapping
    fs::create_dir_all(dir.path().join(".gido/mappings")).unwrap();
    fs::write(dir.path().join(".gido/mappings/requirements.toml"), "").unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("code")
        .arg("create")
        .arg("test-spec");

    // Should generate code and update mapping
    cmd.assert().success();

    // Verify mapping was updated (check if mapping file has content)
    let mapping_content = fs::read_to_string(
        dir.path().join(".gido/mappings/requirements.toml")
    ).unwrap();

    // At minimum, the file should not be empty after generation
    assert!(!mapping_content.trim().is_empty(), "Mapping file should have content after code create");
}

/// Test legacy amen command still works (backward compatibility)
/// This test verifies that the deprecated command still functions
#[test]
#[allow(deprecated)]
fn test_legacy_amen_still_works() {
    let dir = tempdir().unwrap();

    // Create spec with GIDO standard format (G-SFR-XXX-XXX)
    let spec_dir = dir.path().join(".gido/specs/test-spec-legacy");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(spec_dir.join("requirements.md"), r#"
---
spec_id: "test-spec-legacy"
tier: "mvp"
---

### G-SFR-TEST-002: User Profile Service (SHOULD)

WHEN user requests profile, THE SYSTEM SHALL display user information.
"#).unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("amen")
        .arg("test-spec-legacy")
        .arg("--list")  // Use --list to avoid actual code generation (which requires LLM)
        .env("NO_COLOR", "1");  // Suppress deprecation warning colors in test

    // Should still work even though deprecated
    // Note: We use --list to avoid actual code generation which requires LLM access
    cmd.assert().success();
}
