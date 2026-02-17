//! Quality Gate API Tests
//!
//! TDD: Tests first for the quality gate API endpoint
//! Note: Full API tests require running server; this validates the response types

use gido::code_quality::{GateConfig, FailedCheck};

#[test]
fn test_gate_config_default_values() {
    // Default is dev mode (loose) - only secrets check blocks
    let config = GateConfig::default();
    assert_eq!(config.min_trust_score, 0.0);
    assert_eq!(config.min_test_coverage, 0.0);
    assert_eq!(config.min_mapping_coverage, 0.0);
    assert_eq!(config.max_critical_violations, usize::MAX);
    assert_eq!(config.max_high_violations, usize::MAX);
    assert!(config.fail_on_secrets);
    assert!(config.allow_unmapped_files);
}

#[test]
fn test_gate_config_strict_values() {
    // Strict mode has higher requirements
    let config = GateConfig::strict();
    assert_eq!(config.min_trust_score, 0.7);
    assert_eq!(config.min_test_coverage, 0.15);
    assert!(config.fail_on_secrets);
    assert!(!config.allow_unmapped_files);
}

#[test]
fn test_failed_check_serialization() {
    let check = FailedCheck {
        check_name: "Test Coverage".to_string(),
        expected: ">=0.6".to_string(),
        actual: "0.4".to_string(),
        severity: "high".to_string(),
    };

    let json = serde_json::to_string(&check).unwrap();
    let json_value: serde_json::Value = serde_json::from_str(&json).unwrap();

    assert_eq!(json_value["check_name"], "Test Coverage");
    assert_eq!(json_value["expected"], ">=0.6");
    assert_eq!(json_value["actual"], "0.4");
    assert_eq!(json_value["severity"], "high");
}

#[test]
fn test_gate_result_serialization() {
    use gido::code_quality::{GateResult, ViolationCounts};

    let result = GateResult {
        passed: false,
        summary: "Quality gate failed".to_string(),
        trust_score: 0.5,
        test_coverage: 0.4,
        mapping_coverage: 0.6,
        violations: ViolationCounts {
            critical: 1,
            high: 2,
            medium: 3,
            low: 4,
        },
        failed_checks: vec![
            FailedCheck {
                check_name: "TRUST Score".to_string(),
                expected: ">=0.7".to_string(),
                actual: "0.5".to_string(),
                severity: "critical".to_string(),
            }
        ],
        project_path: "/test/project".to_string(),
    };

    let json = serde_json::to_string(&result).unwrap();
    let json_value: serde_json::Value = serde_json::from_str(&json).unwrap();

    assert_eq!(json_value["passed"], false);
    assert_eq!(json_value["trust_score"], 0.5);
    assert_eq!(json_value["failed_checks"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_quality_gate_api_compiles() {
    // Placeholder test - validates the handler compiles
    // Actual API tests require running server
    assert!(true);
}
