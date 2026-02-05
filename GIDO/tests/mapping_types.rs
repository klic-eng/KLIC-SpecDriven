// tests/mapping_types.rs
use gido::mapping::{SpecMapping, MappingFile};

#[test]
fn test_spec_mapping_creation() {
    let mapping = SpecMapping {
        spec_id: "G-SFR-AUTH-001".to_string(),
        files: vec!["src/auth/login.rs".to_string()],
        functions: vec!["authenticate_user".to_string()],
        tests: vec!["tests/auth/login_test.rs".to_string()],
        quality_rules: vec!["no-hardcoded-secrets".to_string()],
    };

    assert_eq!(mapping.spec_id, "G-SFR-AUTH-001");
    assert_eq!(mapping.files.len(), 1);
}

#[test]
fn test_mapping_file_parse() {
    let toml_content = r#"
[G-SFR-AUTH-001]
files = ["src/auth/login.rs"]
functions = ["authenticate_user"]
tests = ["tests/auth/login_test.rs"]
quality_rules = ["no-hardcoded-secrets"]
"#;

    let mapping_file = MappingFile::from_toml(toml_content).unwrap();
    assert!(mapping_file.mappings.contains_key("G-SFR-AUTH-001"));
}
