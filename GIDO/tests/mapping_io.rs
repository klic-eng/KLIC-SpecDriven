// tests/mapping_io.rs
use gido::mapping::{MappingFile, MappingManager, MappingEntry};
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn test_load_mapping_file() {
    let dir = tempdir().unwrap();
    let mapping_path = dir.path().join(".gido/mappings/requirements.toml");
    std::fs::create_dir_all(mapping_path.parent().unwrap()).unwrap();

    let content = r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
"#;
    std::fs::write(&mapping_path, content).unwrap();

    let manager = MappingManager::new(dir.path().to_path_buf());
    let mapping_file = manager.load().unwrap();

    assert!(mapping_file.mappings.contains_key("G-SFR-AUTH-001"));
}

#[test]
fn test_save_mapping_file() {
    let dir = tempdir().unwrap();
    let manager = MappingManager::new(dir.path().to_path_buf());

    let mut mapping_file = MappingFile { mappings: Default::default() };
    let entry = MappingEntry {
        files: vec!["src/test.rs".to_string()],
        functions: vec![],
        tests: vec![],
        quality_rules: vec![],
    };
    mapping_file.mappings.insert("TEST-001".to_string(), entry);

    manager.save(&mapping_file).unwrap();

    let loaded = manager.load().unwrap();
    assert!(loaded.mappings.contains_key("TEST-001"));
}
