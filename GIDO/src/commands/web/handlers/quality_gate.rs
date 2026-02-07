//! Quality Gate API Handler
//!
//! Provides REST API endpoint for quality gate status

use axum::{
    http::StatusCode,
    response::Json,
    extract::Extension,
};
use serde::{Deserialize, Serialize};
use chrono::Utc;
use std::sync::Arc;
use std::time::Duration;

use gido::code_quality::{QualityGate, GateConfig};
use super::super::cache::ApiCache;

/// Quality Gate Status Response
#[derive(Serialize, Deserialize)]
pub struct QualityGateStatusResponse {
    /// Overall gate status
    pub passed: bool,

    /// Number of failed checks
    pub failed_count: usize,

    /// Details of failed checks
    pub failed_checks: Vec<FailedCheckDto>,

    /// ISO 8601 timestamp
    pub timestamp: String,

    /// TRUST score (0.0 - 1.0)
    pub trust_score: f64,

    /// Test coverage (0.0 - 1.0)
    pub test_coverage: f64,

    /// Mapping coverage (0.0 - 1.0)
    pub mapping_coverage: f64,

    /// Summary message
    pub summary: String,
}

/// Failed check DTO for API response
#[derive(Serialize, Deserialize)]
pub struct FailedCheckDto {
    /// Name of the check
    pub check_name: String,

    /// Expected value
    pub expected: String,

    /// Actual value
    pub actual: String,

    /// Severity level
    pub severity: String,
}

impl From<gido::code_quality::FailedCheck> for FailedCheckDto {
    fn from(check: gido::code_quality::FailedCheck) -> Self {
        Self {
            check_name: check.check_name,
            expected: check.expected,
            actual: check.actual,
            severity: check.severity,
        }
    }
}

/// GET /api/quality/gate
///
/// Returns the current quality gate status for the project
pub async fn quality_gate(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityGateStatusResponse>, StatusCode> {
    // Try cache first (30 second TTL for quality gate since it scans codebase)
    let cache_key = "quality_gate_status";
    if let Some(cached) = cache.quality_gate.get(cache_key).await {
        if let Ok(response) = serde_json::from_str::<QualityGateStatusResponse>(&cached) {
            return Ok(Json(response));
        }
    }

    let config = GateConfig::default();
    let gate = QualityGate::new(config);

    // Evaluate the current directory
    let result = gate
        .evaluate_project(".")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let failed_count = result.failed_checks.len();
    let failed_checks: Vec<FailedCheckDto> = result
        .failed_checks
        .into_iter()
        .map(FailedCheckDto::from)
        .collect();

    let response = QualityGateStatusResponse {
        passed: result.passed,
        failed_count,
        failed_checks,
        timestamp: Utc::now().to_rfc3339(),
        trust_score: result.trust_score,
        test_coverage: result.test_coverage,
        mapping_coverage: result.mapping_coverage,
        summary: result.summary,
    };

    // Cache for 30 seconds (quality gate scans are expensive)
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache.quality_gate.set(cache_key.to_string(), json_str, Some(Duration::from_secs(30))).await;
    }

    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_failed_check_dto_serialization() {
        let dto = FailedCheckDto {
            check_name: "Test Coverage".to_string(),
            expected: ">=0.6".to_string(),
            actual: "0.4".to_string(),
            severity: "high".to_string(),
        };

        let json = serde_json::to_string(&dto).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(json_value["check_name"], "Test Coverage");
        assert_eq!(json_value["expected"], ">=0.6");
        assert_eq!(json_value["actual"], "0.4");
        assert_eq!(json_value["severity"], "high");
    }

    #[test]
    fn test_quality_gate_status_response_structure() {
        let response = QualityGateStatusResponse {
            passed: true,
            failed_count: 0,
            failed_checks: vec![],
            timestamp: "2024-01-01T00:00:00+00:00".to_string(),
            trust_score: 0.8,
            test_coverage: 0.7,
            mapping_coverage: 0.9,
            summary: "All checks passed".to_string(),
        };

        let json = serde_json::to_string(&response).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(json_value["passed"], true);
        assert_eq!(json_value["failed_count"], 0);
        assert_eq!(json_value["trust_score"], 0.8);
        assert!(json_value["failed_checks"].is_array());
    }
}
