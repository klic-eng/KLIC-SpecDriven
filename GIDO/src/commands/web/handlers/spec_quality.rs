//! Spec-level Quality API 핸들러
//!
//! 스펙별 품질 분석 REST API 핸들러
//! GET /api/quality/spec/:id - Per-spec quality score with mapped files analysis

use axum::{
    extract::{Extension, Path},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::path::Path as FsPath;
use std::sync::Arc;

use gido::mapping::{MappingManager, MappingEntry};
use gido::code_quality::{RuleChecker, RuleSeverity};
use super::super::cache::ApiCache;

/// Response for GET /api/quality/spec/:id
#[derive(Serialize, Deserialize)]
pub struct SpecQualityResponse {
    pub spec_id: String,
    pub trust_score: f64,
    pub grade: String,
    pub mapped_files: usize,
    pub violations: ViolationCounts,
    pub files: Vec<FileQualitySummary>,
}

/// Violation counts by severity
#[derive(Serialize, Deserialize, Clone, Debug)]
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

/// Per-file quality summary
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileQualitySummary {
    pub path: String,
    pub violations: usize,
    pub score: f64,
}

/// Error response for spec not found
#[derive(Serialize)]
pub struct SpecNotFoundError {
    pub error: String,
    pub spec_id: String,
}

/// GET /api/quality/spec/:id - Get quality report for a specific spec
///
/// Returns TRUST score, violations, and mapped files summary for the given spec ID.
/// Results are cached for 5 minutes.
pub async fn get_spec_quality(
    Path(spec_id): Path<String>,
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<SpecQualityResponse>, StatusCode> {
    // Try cache first with spec-specific key
    let cache_key = format!("quality_spec_{}", spec_id);
    if let Some(cached) = cache.quality_analysis.get(&cache_key).await {
        if let Ok(data) = serde_json::from_str::<SpecQualityResponse>(&cached) {
            return Ok(Json(data));
        }
    }

    // Get current directory
    let project_root = std::env::current_dir()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Load mappings to find files for this spec
    let manager = MappingManager::new();
    let mapping_file = manager.load()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Get mapping entry for this spec
    let entry = mapping_file.mappings.get(&spec_id)
        .ok_or_else(|| {
            Json(serde_json::json!(SpecNotFoundError {
                error: "Spec not found in mappings".to_string(),
                spec_id: spec_id.clone(),
            }))
        })
        .map_err(|_| StatusCode::NOT_FOUND)?;

    // Analyze quality for mapped files
    let result = analyze_spec_quality(&spec_id, entry, &project_root)?;

    // Cache the result for 5 minutes
    if let Ok(json_str) = serde_json::to_string(&result) {
        use std::time::Duration;
        cache.quality_analysis.set(cache_key, json_str, Some(Duration::from_secs(300))).await;
    }

    Ok(Json(result))
}

/// Analyze quality for a spec based on its mapped files
fn analyze_spec_quality(
    spec_id: &str,
    entry: &MappingEntry,
    project_root: &FsPath,
) -> Result<SpecQualityResponse, StatusCode> {
    let checker = RuleChecker::new();
    let mut file_summaries: Vec<FileQualitySummary> = Vec::new();
    let mut total_violations = ViolationCounts {
        critical: 0,
        high: 0,
        medium: 0,
    };

    // Analyze each mapped file
    for file_path in &entry.files {
        let full_path = project_root.join(file_path);

        if !full_path.exists() {
            // Skip non-existent files
            continue;
        }

        let code = std::fs::read_to_string(&full_path)
            .unwrap_or_default();

        if code.is_empty() {
            continue;
        }

        // Run all quality checks
        let violations = checker.check_all(&code, 10, 4, 50, 5);

        // Count violations by severity
        let mut critical = 0usize;
        let mut high = 0usize;
        let mut medium = 0usize;

        for v in &violations {
            match v.severity {
                RuleSeverity::Critical => critical += 1,
                RuleSeverity::High => high += 1,
                RuleSeverity::Medium => medium += 1,
                RuleSeverity::Low => { /* Not counted in summary */ }
            }
        }

        // Calculate file score (0.0 to 1.0)
        // Each violation reduces score based on severity
        let penalty = (critical as f64 * 0.3)
            + (high as f64 * 0.15)
            + (medium as f64 * 0.05);
        let file_score = f64::max(1.0 - penalty, 0.0);

        file_summaries.push(FileQualitySummary {
            path: file_path.clone(),
            violations: violations.len(),
            score: file_score,
        });

        total_violations.critical += critical;
        total_violations.high += high;
        total_violations.medium += medium;
    }

    // Calculate overall TRUST score for the spec
    let trust_score = calculate_spec_trust_score(&total_violations, &file_summaries);

    // Determine grade
    let grade = get_quality_grade(trust_score);

    Ok(SpecQualityResponse {
        spec_id: spec_id.to_string(),
        trust_score,
        grade,
        mapped_files: file_summaries.len(),
        violations: total_violations,
        files: file_summaries,
    })
}

/// Calculate TRUST score based on violations and file scores
fn calculate_spec_trust_score(
    violations: &ViolationCounts,
    file_summaries: &[FileQualitySummary],
) -> f64 {
    // Base score calculation
    let total_penalty = (violations.critical as f64 * 0.25)
        + (violations.high as f64 * 0.10)
        + (violations.medium as f64 * 0.03);

    let base_score = f64::max(1.0 - total_penalty, 0.0);

    // Average file scores if available
    if !file_summaries.is_empty() {
        let avg_file_score: f64 = file_summaries.iter()
            .map(|f| f.score)
            .sum::<f64>() / file_summaries.len() as f64;

        // Weight base score and average file score
        (base_score * 0.7) + (avg_file_score * 0.3)
    } else {
        base_score
    }
}

/// Get quality grade based on trust score
fn get_quality_grade(score: f64) -> String {
    match score {
        s if s >= 0.90 => "Excellent".to_string(),
        s if s >= 0.80 => "Good".to_string(),
        s if s >= 0.70 => "Fair".to_string(),
        s if s >= 0.60 => "Poor".to_string(),
        _ => "Critical".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_violation_counts_total() {
        let counts = ViolationCounts {
            critical: 1,
            high: 2,
            medium: 3,
        };
        assert_eq!(counts.total(), 6);
    }

    #[test]
    fn test_calculate_spec_trust_score_no_files() {
        let violations = ViolationCounts {
            critical: 0,
            high: 0,
            medium: 0,
        };
        let files: Vec<FileQualitySummary> = vec![];
        let score = calculate_spec_trust_score(&violations, &files);
        assert_eq!(score, 1.0);
    }

    #[test]
    fn test_calculate_spec_trust_score_with_violations() {
        let violations = ViolationCounts {
            critical: 1,
            high: 2,
            medium: 4,
        };
        let files: Vec<FileQualitySummary> = vec![];
        let score = calculate_spec_trust_score(&violations, &files);
        // Penalty: 1*0.25 + 2*0.10 + 4*0.03 = 0.25 + 0.20 + 0.12 = 0.57
        // Score: 1.0 - 0.57 = 0.43
        assert!((score - 0.43).abs() < 0.01);
    }

    #[test]
    fn test_get_quality_grade() {
        assert_eq!(get_quality_grade(0.95), "Excellent");
        assert_eq!(get_quality_grade(0.85), "Good");
        assert_eq!(get_quality_grade(0.75), "Fair");
        assert_eq!(get_quality_grade(0.65), "Poor");
        assert_eq!(get_quality_grade(0.50), "Critical");
    }
}
