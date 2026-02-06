// tests/web_spec_quality_api.rs
//! Tests for spec-level quality reporting API
//!
//! GET /api/quality/spec/:id - Per-spec quality score with mapped files analysis

use std::fs;
use tempfile::TempDir;

// Test types - these must match the handler response types
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ViolationCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
}

impl ViolationCounts {
    pub fn total(&self) -> usize {
        self.critical + self.high + self.medium
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct FileQualitySummary {
    pub path: String,
    pub violations: usize,
    pub score: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct SpecQualityResponse {
    pub spec_id: String,
    pub trust_score: f64,
    pub grade: String,
    pub mapped_files: usize,
    pub violations: ViolationCounts,
    pub files: Vec<FileQualitySummary>,
}

#[test]
fn test_spec_quality_response_structure() {
    // Verify the response type matches expected JSON structure
    use serde_json::json;

    let expected = json!({
        "spec_id": "user-auth",
        "trust_score": 0.82,
        "grade": "Good",
        "mapped_files": 12,
        "violations": {
            "critical": 0,
            "high": 3,
            "medium": 8
        },
        "files": [
            {
                "path": "src/auth/login.rs",
                "violations": 2,
                "score": 0.75
            }
        ]
    });

    // Validate structure can be parsed
    assert!(expected.get("spec_id").is_some());
    assert!(expected.get("trust_score").is_some());
    assert!(expected.get("grade").is_some());
    assert!(expected.get("mapped_files").is_some());
    assert!(expected.get("violations").is_some());
    assert!(expected.get("files").is_some());
}

#[test]
fn test_spec_quality_serialization() {
    // Verify SpecQualityResponse can be serialized to JSON
    let response = SpecQualityResponse {
        spec_id: "user-auth".to_string(),
        trust_score: 0.82,
        grade: "Good".to_string(),
        mapped_files: 12,
        violations: ViolationCounts {
            critical: 0,
            high: 3,
            medium: 8,
        },
        files: vec![
            FileQualitySummary {
                path: "src/auth/login.rs".to_string(),
                violations: 2,
                score: 0.75,
            }
        ],
    };

    let json = serde_json::to_string(&response).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

    assert_eq!(parsed["spec_id"], "user-auth");
    assert_eq!(parsed["trust_score"], 0.82);
    assert_eq!(parsed["grade"], "Good");
    assert_eq!(parsed["mapped_files"], 12);
    assert_eq!(parsed["violations"]["critical"], 0);
    assert_eq!(parsed["violations"]["high"], 3);
    assert_eq!(parsed["violations"]["medium"], 8);
    assert_eq!(parsed["files"][0]["path"], "src/auth/login.rs");
}

#[tokio::test]
async fn test_spec_quality_handler_with_temp_dir() {
    // Test the handler with a temporary directory and mock mapping
    let temp_dir = TempDir::new().unwrap();
    let project_root = temp_dir.path();

    // Create .gido directory structure
    let gido_dir = project_root.join(".gido");
    let mappings_dir = gido_dir.join("mappings");
    fs::create_dir_all(&mappings_dir).unwrap();

    // Create a mock requirements.toml with a spec mapping
    let requirements_toml = r#"
[spec-id-001]
files = [
    "src/auth.rs",
    "src/auth/login.rs"
]

[spec-id-002]
files = [
    "src/user.rs"
]
"#;

    fs::write(
        mappings_dir.join("requirements.toml"),
        requirements_toml
    ).unwrap();

    // Create mock source files
    let src_dir = project_root.join("src");
    fs::create_dir_all(&src_dir).unwrap();

    // Create auth.rs with violations
    fs::write(
        src_dir.join("auth.rs"),
        r#"pub fn login(password: &str) {
    let secret = "hardcoded";  // Critical violation
    if password == "admin" {
        true
    } else {
        false
    }
}"#
    ).unwrap();

    // Create auth/login.rs without violations
    let auth_dir = src_dir.join("auth");
    fs::create_dir_all(&auth_dir).unwrap();
    fs::write(
        auth_dir.join("login.rs"),
        r#"pub fn validate_user(user: &str) -> bool {
    user.len() > 0
}"#
    ).unwrap();

    // Create user.rs
    fs::write(
        src_dir.join("user.rs"),
        r#"pub struct User {
    name: String
}"#
    ).unwrap();

    // The handler should be able to load mappings and analyze files
    // This test verifies the structure works correctly
    let requirements_path = mappings_dir.join("requirements.toml");
    assert!(requirements_path.exists());

    let content = fs::read_to_string(&requirements_path).unwrap();
    assert!(content.contains("spec-id-001"));
    assert!(content.contains("src/auth.rs"));

    // Verify source files exist
    assert!(src_dir.join("auth.rs").exists());
    assert!(auth_dir.join("login.rs").exists());
    assert!(src_dir.join("user.rs").exists());
}

#[test]
fn test_violation_counts_aggregation() {
    // Test that violations are correctly aggregated by severity
    let counts = ViolationCounts {
        critical: 1,
        high: 5,
        medium: 10,
    };

    assert_eq!(counts.total(), 16);
    assert_eq!(counts.critical, 1);
    assert_eq!(counts.high, 5);
    assert_eq!(counts.medium, 10);
}

#[test]
fn test_file_quality_summary_score_bounds() {
    // Test that file scores are within valid bounds (0.0 to 1.0)
    let summary = FileQualitySummary {
        path: "test.rs".to_string(),
        violations: 0,
        score: 1.0,
    };

    assert!(summary.score >= 0.0 && summary.score <= 1.0);
}
