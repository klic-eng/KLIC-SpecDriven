//! Quality API 핸들러
//!
//! 품질 분석 및 리포트 REST API 핸들러

use axum::{
    http::StatusCode,
    response::Json,
    extract::Extension,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

use gido::code_quality::{TRUSTScore, MetricValue, RuleChecker};
use super::quality_trends::{save_quality_snapshot, QualityScores};
use super::super::cache::ApiCache;

#[derive(Serialize, Deserialize)]
pub struct QualityAnalysisResponse {
    pub trust_score: f64,
    pub grade: String,
    pub metrics: MetricScores,
    pub file_count: usize,
    pub violation_count: usize,
}

#[derive(Serialize, Deserialize)]
pub struct MetricScores {
    pub test: f64,
    pub refactor: f64,
    pub usability: f64,
    pub security: f64,
    pub time: f64,
}

#[derive(Deserialize)]
pub struct QualityCheckRequest {
    pub path: String,
    pub max_complexity: Option<usize>,
}

#[derive(Serialize)]
pub struct QualityCheckResponse {
    pub violations: Vec<ViolationInfo>,
    pub total_count: usize,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ViolationInfo {
    pub rule_id: String,
    pub file: String,
    pub line: usize,
    pub message: String,
    pub severity: String,
}

/// Per-file violation summary (matches frontend CodeFileViolation)
#[derive(Serialize, Deserialize, Clone)]
pub struct CodeFileViolation {
    pub path: String,
    pub violation_count: usize,
    pub critical_count: usize,
    pub violations: Vec<ViolationInfo>,
}

/// Response for GET /api/quality/code (matches frontend CodeQualityResponse)
#[derive(Serialize, Deserialize)]
pub struct CodeQualityResponse {
    pub files: Vec<CodeFileViolation>,
    pub total_files: usize,
    pub total_violations: usize,
}

#[derive(Serialize)]
pub struct QualityReportResponse {
    pub format: String,
    pub content: String,
    pub generated_at: String,
}

pub async fn analyze_quality(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<QualityAnalysisResponse>, StatusCode> {
    // Try cache first
    let cache_key = "quality_analyze_global";
    if let Some(cached) = cache.quality_analysis.get(cache_key).await {
        if let Ok(data) = serde_json::from_str::<QualityAnalysisResponse>(&cached) {
            return Ok(Json(data));
        }
    }

    let _project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let checker = RuleChecker::new();

    let mut secret_count = 0;
    let mut complexity_count = 0;
    let mut file_count = 0;

    let target_path = PathBuf::from(".");
    if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(&target_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                    if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") {
                        file_count += 1;
                        if let Ok(code) = std::fs::read_to_string(entry.path()) {
                            secret_count += checker.check_secrets(&code).len();
                            complexity_count += checker.check_complexity(&code, 10).len();
                        }
                    }
                }
            }
        }
    }

    // Calculate TRUST score based on findings
    let test_score = MetricValue::Percentage(75.0);
    let refactor_score = if complexity_count > 0 {
        MetricValue::Percentage(60.0)
    } else {
        MetricValue::Percentage(90.0)
    };
    let usability_score = MetricValue::Percentage(80.0);
    let security_score = if secret_count > 0 {
        MetricValue::Percentage(50.0)
    } else {
        MetricValue::Percentage(95.0)
    };
    let time_score = MetricValue::Score(4);

    let trust = TRUSTScore {
        test: test_score,
        refactor: refactor_score,
        usability: usability_score,
        security: security_score,
        time: time_score,
    };

    let overall = trust.calculate_overall();
    let grade = trust.get_grade();

    // Auto-save quality snapshot for trends tracking
    // Use "global" as spec_id for project-wide analysis
    let scores = QualityScores {
        trust_score: overall,
        t_map: 0.0,  // Not calculated in project-wide analysis
        r_syntax: 0.0,
        u_std: 0.0,
        s_sec: security_score.to_percentage(),
        t_cov: test_score.to_percentage(),
    };
    let _ = save_quality_snapshot("global", &scores);  // Non-blocking: save fails silently

    let response = QualityAnalysisResponse {
        trust_score: overall,
        grade: grade.as_str().to_string(),
        metrics: MetricScores {
            test: test_score.to_percentage(),
            refactor: refactor_score.to_percentage(),
            usability: usability_score.to_percentage(),
            security: security_score.to_percentage(),
            time: time_score.to_percentage(),
        },
        file_count,
        violation_count: secret_count + complexity_count,
    };

    // Cache the result
    if let Ok(json_str) = serde_json::to_string(&response) {
        cache.quality_analysis.set(cache_key.to_string(), json_str, None).await;
    }

    Ok(Json(response))
}

pub async fn check_quality(Json(payload): Json<QualityCheckRequest>) -> Result<Json<QualityCheckResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let checker = RuleChecker::new();
    let target_path = project_root.join(&payload.path);
    let max_complexity = payload.max_complexity.unwrap_or(10);

    let mut all_violations = Vec::new();

    if target_path.is_file() {
        if let Ok(code) = std::fs::read_to_string(&target_path) {
            all_violations.extend(checker.check_secrets(&code));
            all_violations.extend(checker.check_complexity(&code, max_complexity));
        }
    }

    let display_path = payload.path.clone();
    let violations: Vec<ViolationInfo> = all_violations.iter().map(|v| {
        ViolationInfo {
            rule_id: v.rule_id.clone(),
            file: display_path.clone(),
            line: v.line,
            message: v.message.clone(),
            severity: format!("{:?}", v.severity),
        }
    }).collect();

    let total_count = violations.len();

    Ok(Json(QualityCheckResponse {
        violations,
        total_count,
    }))
}

/// Query parameters for report generation
#[derive(Deserialize)]
pub struct ReportQuery {
    /// Output format: json, markdown, html (default: json)
    pub format: Option<String>,
}

pub async fn generate_report(
    query: axum::extract::Query<ReportQuery>,
) -> Result<Json<QualityReportResponse>, StatusCode> {
    use crate::commands::quality::report::{QualityReportGenerator, to_json, to_markdown, to_html};

    let specs_dir = crate::gido_paths::specs_dir();
    let fmt = query.format.as_deref().unwrap_or("json");

    if !specs_dir.exists() {
        // No specs directory — return empty report
        return Ok(Json(QualityReportResponse {
            format: fmt.to_string(),
            content: match fmt {
                "markdown" | "md" => "# 품질 리포트\n\n스펙이 없습니다. `gido spec new`로 스펙을 생성하세요.".to_string(),
                "html" => "<h1>품질 리포트</h1><p>스펙이 없습니다.</p>".to_string(),
                _ => r#"{"summary":{"total_specs":0,"overall_score":0}}"#.to_string(),
            },
            generated_at: chrono::Local::now().to_rfc3339(),
        }));
    }

    let generator = QualityReportGenerator::new(specs_dir);
    let report = generator.generate().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let content = match fmt {
        "markdown" | "md" => to_markdown(&report),
        "html" => to_html(&report),
        _ => to_json(&report).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    };

    Ok(Json(QualityReportResponse {
        format: fmt.to_string(),
        content,
        generated_at: chrono::Local::now().to_rfc3339(),
    }))
}

/// GET /api/quality/code — file-level violation details
pub async fn code_quality(
    Extension(cache): Extension<Arc<ApiCache>>,
) -> Result<Json<CodeQualityResponse>, StatusCode> {
    // Try cache first
    let cache_key = "quality_code_global";
    if let Some(cached) = cache.quality_code.get(cache_key).await {
        if let Ok(data) = serde_json::from_str::<CodeQualityResponse>(&cached) {
            return Ok(Json(data));
        }
    }

    let checker = RuleChecker::new();
    let target_path = PathBuf::from(".");

    let mut file_violations: Vec<CodeFileViolation> = Vec::new();
    let mut total_violations = 0usize;

    if target_path.is_dir() {
        for entry in walkdir::WalkDir::new(&target_path)
            .follow_links(true)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();

            // Skip target/, node_modules/, .git/
            let path_str = path.to_string_lossy();
            if path_str.contains("/target/")
                || path_str.contains("/node_modules/")
                || path_str.contains("/.git/")
            {
                continue;
            }

            let _ext = match path.extension().and_then(|e| e.to_str()) {
                Some(ext) if matches!(ext, "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go") => ext,
                _ => continue,
            };

            let code = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let raw_violations = checker.check_all(&code, 10, 4, 50, 5);
            if raw_violations.is_empty() {
                continue;
            }

            let display_path = path.strip_prefix("./").unwrap_or(path).display().to_string();
            let mut critical_count = 0usize;

            let violations: Vec<ViolationInfo> = raw_violations
                .iter()
                .map(|v| {
                    if matches!(v.severity, gido::code_quality::RuleSeverity::Critical) {
                        critical_count += 1;
                    }
                    ViolationInfo {
                        rule_id: v.rule_id.clone(),
                        file: display_path.clone(),
                        line: v.line,
                        message: v.message.clone(),
                        severity: format!("{:?}", v.severity),
                    }
                })
                .collect();

            let count = violations.len();
            total_violations += count;

            file_violations.push(CodeFileViolation {
                path: display_path,
                violation_count: count,
                critical_count,
                violations,
            });
        }
    }

    // Sort by violation count descending
    file_violations.sort_by(|a, b| b.violation_count.cmp(&a.violation_count));

    let total_files = file_violations.len();

    let response = CodeQualityResponse {
        files: file_violations.clone(),
        total_files,
        total_violations,
    };

    // Cache the result for 5 minutes
    if let Ok(json_str) = serde_json::to_string(&response) {
        use std::time::Duration;
        cache.quality_code.set(cache_key.to_string(), json_str, Some(Duration::from_secs(300))).await;
    }

    Ok(Json(response))
}
