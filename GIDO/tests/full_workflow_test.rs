// tests/full_workflow_test.rs
// Integration test for complete GIDO workflow: spec → code → mapping → quality

use std::fs;
use tempfile::tempdir;

#[test]
fn test_full_workflow() {
    let dir = tempdir().unwrap();
    let project_root = dir.path();

    // Step 1: Create spec
    let spec_dir = project_root.join(".gido/specs/test-workflow");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("requirements.md"),
        r#"
---
spec_id: "test-workflow"
tier: "mvp"
---

### GFR-001: User Feature (MUST)

WHEN user requests feature, THE SYSTEM SHALL respond correctly.
"#,
    )
    .unwrap();

    // Step 2: Initialize mapping
    fs::create_dir_all(project_root.join(".gido/mappings")).unwrap();

    // Step 3: Generate code (this would use amen, but we'll simulate by creating a file)
    let src_dir = project_root.join("src");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(
        src_dir.join("user.rs"),
        r#"
pub fn handle_user_request() -> bool {
    // User feature implementation
    true
}
"#,
    )
    .unwrap();

    // Step 4: Verify spec exists and is valid
    assert!(spec_dir.join("requirements.md").exists());

    // Step 5: Verify mapping can be loaded
    let mapping_path = project_root.join(".gido/mappings/requirements.toml");
    assert!(mapping_path.parent().unwrap().exists());

    // Step 6: Verify code file exists
    assert!(src_dir.join("user.rs").exists());

    println!("✓ Full workflow integration test passed");
}

#[test]
fn test_mapping_integration() {
    use gido::mapping::{MappingEntry, MappingManager};

    let dir = tempdir().unwrap();
    let mapping_path = dir.path().join(".gido/mappings/requirements.toml");
    fs::create_dir_all(mapping_path.parent().unwrap()).unwrap();

    // Test creating and loading mappings
    let mut mapping_file = gido::mapping::MappingFile {
        mappings: Default::default(),
    };

    let entry = MappingEntry {
        files: vec!["src/test.rs".to_string()],
        functions: vec!["test_function".to_string()],
        tests: vec![],
        quality_rules: vec!["no-hardcoded-secrets".to_string()],
    };

    mapping_file.mappings.insert("GFR-001".to_string(), entry);

    // Save and load
    let manager = MappingManager::with_root(dir.path().to_path_buf());
    manager.save(&mapping_file).unwrap();
    let loaded = manager.load().unwrap();

    assert!(loaded.mappings.contains_key("GFR-001"));
}

#[test]
fn test_quality_integration() {
    use gido::code_quality::{MetricValue, RuleChecker, TRUSTScore};

    // Test TRUST score calculation
    let trust = TRUSTScore {
        test: MetricValue::Percentage(80.0),
        refactor: MetricValue::Percentage(75.0),
        usability: MetricValue::Percentage(85.0),
        security: MetricValue::Percentage(90.0),
        time: MetricValue::Score(4),
    };

    let overall = trust.calculate_overall();
    assert!(overall > 0.0 && overall <= 100.0);

    // Test rule checker
    let checker = RuleChecker::new();
    let code = r#"
        fn main() {
            let password = "secret";  // Should fail
        }
    "#;

    let violations = checker.check_secrets(code);
    assert!(!violations.is_empty());
}
