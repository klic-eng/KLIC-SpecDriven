//! Quality API 핸들러
//!
//! 품질 분석 및 리포트 REST API 핸들러

use axum::{
    extract::Path,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use gido::code_quality::{TRUSTScore, MetricValue, QualityGrade, RuleChecker};

#[derive(Serialize)]
pub struct QualityAnalysisResponse {
    pub trust_score: f64,
    pub grade: String,
    pub metrics: MetricScores,
    pub file_count: usize,
    pub violation_count: usize,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
pub struct ViolationInfo {
    pub rule_id: String,
    pub line: usize,
    pub message: String,
    pub severity: String,
}

#[derive(Serialize)]
pub struct QualityReportResponse {
    pub format: String,
    pub content: String,
    pub generated_at: String,
}

pub async fn analyze_quality() -> Result<Json<QualityAnalysisResponse>, StatusCode> {
    let project_root = std::env::current_dir().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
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

    Ok(Json(QualityAnalysisResponse {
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
    }))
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

    let violations: Vec<ViolationInfo> = all_violations.iter().map(|v| {
        ViolationInfo {
            rule_id: v.rule_id.clone(),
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

pub async fn generate_report() -> Result<Json<QualityReportResponse>, StatusCode> {
    let trust_score = 85.0; // Would be calculated from actual analysis
    let grade = "Good"; // Would be calculated

    let content = format!(
        "GIDO 품질 리포트\n\
        생성일: {}\n\
        TRUST 점수: {:.1}\n\
        등급: {}",
        chrono::Local::now().format("%Y-%m-%d"),
        trust_score,
        grade
    );

    Ok(Json(QualityReportResponse {
        format: "text".to_string(),
        content,
        generated_at: chrono::Local::now().to_rfc3339(),
    }))
}
