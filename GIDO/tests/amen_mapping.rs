// tests/amen_mapping.rs
use assert_cmd::Command;
use tempfile::tempdir;
use std::fs;

#[test]
fn test_amen_updates_mapping() {
    let dir = tempdir().unwrap();

    // Create spec with format that satisfies both validation and plan generation
    // ID format must match amen's regex: ([A-Z]{2,4}-\d{3})
    let spec_dir = dir.path().join(".gido/specs/test-spec");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(spec_dir.join("requirements.md"), r#"
---
spec_id: "test-spec"
tier: "mvp"
---

### GFR-001: User Authentication Service (MUST)

WHEN user submits credentials, THE SYSTEM SHALL authenticate the user.

This requirement includes model data, service logic, and API handler for requests.
"#).unwrap();

    // Initialize mapping
    fs::create_dir_all(dir.path().join(".gido/mappings")).unwrap();
    fs::write(dir.path().join(".gido/mappings/requirements.toml"), "").unwrap();

    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.current_dir(dir.path())
        .arg("amen")
        .arg("test-spec");  // Generate actual code to trigger mapping update

    // Should generate code and update mapping
    cmd.assert().success();

    // Verify mapping was updated (check if mapping file has content)
    let mapping_content = fs::read_to_string(
        dir.path().join(".gido/mappings/requirements.toml")
    ).unwrap();

    // At minimum, the file should not be empty after generation
    assert!(!mapping_content.trim().is_empty(), "Mapping file should have content after amen generate");
}
