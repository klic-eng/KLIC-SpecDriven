//! # Auto-Fix Web API Handlers
//!
//! 웹 대시보드용 Auto-Fix API 핸들러

use axum::{
    extract::{Path, Query, State},
    response::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auto_fix::{FixEngine, FixGenerator, AutoFixConfig, generate_session_id};
use crate::auto_fix::types::*;
use crate::commands::web::types::*;
use crate::commands::web::helpers::find_specs_dir;

/// 애플리케이션 상태
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<RwLock<AutoFixConfig>>,
    pub sessions: Arc<RwLock<std::collections::HashMap<String, FixSession>>>,
}

/// 이슈 목록 쿼리 파라미터
#[derive(Debug, Deserialize)]
pub struct IssuesQuery {
    pub spec_id: Option<String>,
    pub severity: Option<String>,
    pub auto_fixable_only: Option<bool>,
}

/// 이슈 목록 조회 핸들러
pub async fn issues_handler(
    State(state): State<AppState>,
    Query(params): Query<IssuesQuery>,
) -> Result<Json<IssuesResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;

    let mut all_issues = Vec::new();

    let target_specs = if let Some(spec_id) = &params.spec_id {
        vec![specs_dir.join(spec_id)]
    } else {
        std::fs::read_dir(&specs_dir)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.path())
            .collect()
    };

    for spec_dir in target_specs {
        let spec_id = spec_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let req_path = spec_dir.join("requirements.md");
        if !req_path.exists() {
            continue;
        }

        let content = std::fs::read_to_string(&req_path).unwrap_or_default();
        let engine = FixEngine::new().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let mut issues = engine.analyze(&spec_id, &content);

        // 필터링
        if let Some(sev) = &params.severity {
            let filter_severity = match sev.as_str() {
                "error" => FixSeverity::Error,
                "warning" => FixSeverity::Warning,
                "suggestion" => FixSeverity::Suggestion,
                "info" => FixSeverity::Info,
                _ => continue,
            };
            issues.retain(|i| i.severity == filter_severity);
        }

        if params.auto_fixable_only.unwrap_or(false) {
            issues.retain(|i| i.auto_fixable);
        }

        all_issues.extend(issues);
    }

    Json(IssuesResponse {
        issues: all_issues,
        total: all_issues.len() as u32,
    })
}

/// 분석 요청
#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    pub spec_id: String,
}

/// 분석 결과 핸들러
pub async fn analyze_handler(
    State(state): State<AppState>,
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<FixAnalysis>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = specs_dir.join(&req.spec_id);

    if !spec_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let req_path = spec_dir.join("requirements.md");
    let content = std::fs::read_to_string(&req_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let engine = FixEngine::new().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let issues = engine.analyze(&req.spec_id, &content);
    let analysis = engine.create_analysis(&req.spec_id, &issues);

    Json(analysis)
}

/// 수정 제안 생성 요청
#[derive(Debug, Deserialize)]
pub struct GenerateRequest {
    pub spec_id: String,
    pub issue_ids: Vec<String>,
    pub use_llm: Option<bool>,
    pub style: Option<String>,
}

/// 수정 제안 생성 핸들러
pub async fn generate_handler(
    State(state): State<AppState>,
    Json(req): Json<GenerateRequest>,
) -> Result<Json<GenerateResponse>, StatusCode> {
    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let spec_dir = specs_dir.join(&req.spec_id);

    if !spec_dir.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let req_path = spec_dir.join("requirements.md");
    let content = std::fs::read_to_string(&req_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let engine = FixEngine::new().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut all_issues = engine.analyze(&req.spec_id, &content);

    // 요청된 이슈만 필터링
    all_issues.retain(|i| req.issue_ids.contains(&i.id));

    let mut enhanced_issues = Vec::new();

    // LLM 사용 시
    if req.use_llm.unwrap_or(false) {
        let config = state.config.read().await;
        let api_key = config.api_key.as_ref()
            .ok_or(StatusCode::BAD_REQUEST)?;

        let generator = FixGenerator::new(api_key.clone());
        let llm_request = LlmFixRequest {
            spec_id: req.spec_id.clone(),
            content: content.clone(),
            issue_ids: req.issue_ids.clone(),
            context: None,
            style: match req.style.as_deref() {
                Some("minimal") => FixStyle::Minimal,
                Some("verbose") => FixStyle::Verbose,
                Some("examples") => FixStyle::WithExamples,
                _ => FixStyle::TemplateCompliant,
            },
        };

        match tokio::time::timeout(
            std::time::Duration::from_secs(60),
            generator.generate_fixes(&llm_request)
        ).await {
            Ok(Ok(llm_issues)) => enhanced_issues = llm_issues,
            Ok(Err(_)) | Err(_) => {
                // 타임아웃이나 오류 시 기본 이슈 사용
                enhanced_issues = all_issues;
            }
        }
    } else {
        enhanced_issues = all_issues;
    }

    // 세션 생성
    let session_id = generate_session_id();
    let session = FixSession {
        id: session_id.clone(),
        spec_id: req.spec_id,
        created_at: chrono::Local::now().to_rfc3339(),
        issues: enhanced_issues.clone(),
        applied_fixes: vec![],
        status: FixSessionStatus::Ready,
    };

    let mut sessions = state.sessions.write().await;
    sessions.insert(session_id.clone(), session);

    Json(GenerateResponse {
        session_id,
        issues: enhanced_issues,
        estimated_time_minutes: enhanced_issues.len() as u32 * 5,
    })
}

/// 일괄 적용 요청
#[derive(Debug, Deserialize)]
pub struct ApplyRequest {
    pub session_id: String,
    pub issue_ids: Vec<String>,
    pub backup: Option<bool>,
}

/// 일괄 적용 핸들러
pub async fn apply_handler(
    State(state): State<AppState>,
    Json(req): Json<ApplyRequest>,
) -> Result<Json<ApplyResponse>, StatusCode> {
    let sessions = state.sessions.read().await;
    let session = sessions.get(&req.session_id)
        .ok_or(StatusCode::NOT_FOUND)?;

    let specs_dir = find_specs_dir().ok_or(StatusCode::NOT_FOUND)?;
    let req_path = specs_dir.join(&session.spec_id).join("requirements.md");

    if !req_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let backup = req.backup.unwrap_or(true);
    let backup_path = if backup {
        Some(crate::auto_fix::backup_spec_file(&req_path)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .to_str()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?
            .to_string())
    } else {
        None
    };

    let mut content = std::fs::read_to_string(&req_path)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut lines: Vec<&str> = content.lines().collect();

    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for issue in &session.issues {
        if !req.issue_ids.contains(&issue.id) {
            continue;
        }

        if let Some(line_num) = issue.line {
            if line_num > 0 && line_num <= lines.len() {
                if issue.auto_fixable {
                    lines[line_num - 1] = &issue.suggestion.content;
                    succeeded.push(issue.id.clone());
                } else {
                    failed.push(FixError {
                        issue_id: issue.id.clone(),
                        error: "LLM 생성 필요 - 웹 인터페이스에서 지원하지 않음".to_string(),
                    });
                }
            }
        }
    }

    let new_content = lines.join("\n");
    std::fs::write(&req_path, new_content)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 세션 업데이트
    drop(sessions);
    let mut sessions = state.sessions.write().await;
    if let Some(session) = sessions.get_mut(&req.session_id) {
        session.status = FixSessionStatus::Completed;
        for issue_id in &succeeded {
            session.applied_fixes.push(AppliedFix {
                issue_id: issue_id.clone(),
                applied_at: chrono::Local::now().to_rfc3339(),
                original: String::new(), // 실제로는 원본 저장 필요
                modified: String::new(),
                method: FixMethod::Manual,
            });
        }
    }

    Json(ApplyResponse {
        session_id: req.session_id,
        succeeded,
        failed,
        backup_path,
    })
}

/// 세션 상태 조회 핸들러
pub async fn session_handler(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<FixSession>, StatusCode> {
    let sessions = state.sessions.read().await;
    let session = sessions.get(&session_id)
        .ok_or(StatusCode::NOT_FOUND)?;

    Json(session.clone())
}

/// 세션 목록 핸들러
pub async fn sessions_handler(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let sessions = state.sessions.read().await;
    let session_list: Vec<_> = sessions.values()
        .map(|s| serde_json::json!({
            "id": s.id,
            "spec_id": s.spec_id,
            "created_at": s.created_at,
            "status": format!("{:?}", s.status),
            "issues_count": s.issues.len(),
            "applied_count": s.applied_fixes.len(),
        }))
        .collect();

    Json(serde_json::json!({
        "sessions": session_list,
        "total": session_list.len(),
    }))
}

// ═══════════════════════════════════════════════════════════════════════════
// Response Types
// ═══════════════════════════════════════════════════════════════════════════

/// 이슈 목록 응답
#[derive(Serialize)]
pub struct IssuesResponse {
    pub issues: Vec<FixIssue>,
    pub total: u32,
}

/// 생성 응답
#[derive(Serialize)]
pub struct GenerateResponse {
    pub session_id: String,
    pub issues: Vec<FixIssue>,
    pub estimated_time_minutes: u32,
}

/// 적용 응답
#[derive(Serialize)]
pub struct ApplyResponse {
    pub session_id: String,
    pub succeeded: Vec<String>,
    pub failed: Vec<FixError>,
    pub backup_path: Option<String>,
}
