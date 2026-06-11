//! Change Web API 핸들러
//!
//! REST API for change proposal management

use axum::{extract::Path, http::StatusCode, Json};
use serde::{Deserialize, Serialize};

use crate::commands::change::{
    helpers::{
        delta_file_path, list_changes, load_change, next_change_id, safe_delta_apply_path,
        save_change, spec_exists,
    },
    types::{ChangeProposal, ChangeStatus, ChangeSummary},
};

/// API 응답 타입
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.to_string()),
        }
    }
}

/// 변경 목록 응답
#[derive(Serialize)]
pub struct ChangeListResponse {
    pub changes: Vec<ChangeSummary>,
    pub total: usize,
    pub by_status: ChangeCountByStatus,
}

/// 상태별 카운트
#[derive(Serialize)]
pub struct ChangeCountByStatus {
    pub draft: usize,
    pub proposed: usize,
    pub approved: usize,
    pub applied: usize,
    pub archived: usize,
    pub rejected: usize,
}

/// 변경 생성 요청
#[derive(Deserialize)]
pub struct CreateChangeRequest {
    pub title: String,
    pub reason: String,
    #[serde(default)]
    pub specs: Vec<String>,
    pub description: Option<String>,
    pub impact: Option<String>,
}

/// 변경 수정 요청
#[derive(Deserialize)]
pub struct UpdateChangeRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub impact: Option<String>,
    pub add_specs: Option<Vec<String>>,
    pub remove_specs: Option<Vec<String>>,
}

/// 상태 변경 요청
#[derive(Deserialize)]
pub struct StatusChangeRequest {
    pub status: String,
    pub message: Option<String>,
}

/// 적용 요청
#[derive(Deserialize)]
pub struct ApplyRequest {
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub force: bool,
}

/// GET /api/changes - 변경 목록
pub async fn changes_list_handler() -> Result<Json<ApiResponse<ChangeListResponse>>, StatusCode> {
    match list_changes() {
        Ok(proposals) => {
            let summaries: Vec<ChangeSummary> = proposals.iter().map(ChangeSummary::from).collect();

            let by_status = ChangeCountByStatus {
                draft: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Draft)
                    .count(),
                proposed: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Proposed)
                    .count(),
                approved: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Approved)
                    .count(),
                applied: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Applied)
                    .count(),
                archived: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Archived)
                    .count(),
                rejected: proposals
                    .iter()
                    .filter(|p| p.status == ChangeStatus::Rejected)
                    .count(),
            };

            let total = summaries.len();

            Ok(Json(ApiResponse::ok(ChangeListResponse {
                changes: summaries,
                total,
                by_status,
            })))
        }
        Err(e) => Ok(Json(ApiResponse::err(&e))),
    }
}

/// POST /api/changes - 변경 생성
pub async fn create_change_handler(
    Json(req): Json<CreateChangeRequest>,
) -> Result<Json<ApiResponse<ChangeProposal>>, StatusCode> {
    // ID 생성
    let id = match next_change_id() {
        Ok(id) => id,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    // 제안 생성
    let mut proposal = ChangeProposal::new(&id, &req.title, &req.reason);

    if let Some(desc) = req.description {
        proposal.description = desc;
    }
    if let Some(impact) = req.impact {
        proposal.impact = impact;
    }

    // 스펙 추가
    for spec_id in &req.specs {
        if spec_exists(spec_id) {
            proposal.add_spec(spec_id);
        }
    }

    // 저장
    if let Err(e) = save_change(&proposal) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(proposal)))
}

/// GET /api/changes/{id} - 변경 상세
pub async fn change_detail_handler(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<ChangeProposal>>, StatusCode> {
    match load_change(&id) {
        Ok(proposal) => Ok(Json(ApiResponse::ok(proposal))),
        Err(e) => Ok(Json(ApiResponse::err(&e))),
    }
}

/// PUT /api/changes/{id} - 변경 수정
pub async fn update_change_handler(
    Path(id): Path<String>,
    Json(req): Json<UpdateChangeRequest>,
) -> Result<Json<ApiResponse<ChangeProposal>>, StatusCode> {
    let mut proposal = match load_change(&id) {
        Ok(p) => p,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    // draft 상태에서만 수정 가능
    if proposal.status != ChangeStatus::Draft {
        return Ok(Json(ApiResponse::err(&format!(
            "draft 상태에서만 수정할 수 있습니다 (현재: {})",
            proposal.status.as_str()
        ))));
    }

    // 업데이트
    if let Some(title) = req.title {
        proposal.title = title;
    }
    if let Some(desc) = req.description {
        proposal.description = desc;
    }
    if let Some(impact) = req.impact {
        proposal.impact = impact;
    }

    // 스펙 추가
    if let Some(specs) = req.add_specs {
        for spec_id in &specs {
            if spec_exists(spec_id) {
                proposal.add_spec(spec_id);
            }
        }
    }

    // 스펙 제거
    if let Some(specs) = req.remove_specs {
        for spec_id in &specs {
            proposal.remove_spec(spec_id);
        }
    }

    proposal.updated_at = chrono::Utc::now().to_rfc3339();

    // 저장
    if let Err(e) = save_change(&proposal) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(proposal)))
}

/// POST /api/changes/{id}/status - 상태 변경
pub async fn change_status_handler(
    Path(id): Path<String>,
    Json(req): Json<StatusChangeRequest>,
) -> Result<Json<ApiResponse<ChangeProposal>>, StatusCode> {
    let mut proposal = match load_change(&id) {
        Ok(p) => p,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    let new_status = match ChangeStatus::from_str(&req.status) {
        Some(s) => s,
        None => {
            return Ok(Json(ApiResponse::err(&format!(
                "잘못된 상태: {} (draft, proposed, approved, rejected 중 하나)",
                req.status
            ))));
        }
    };

    // 상태 전이
    if let Err(e) = proposal.set_status(new_status, req.message) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 저장
    if let Err(e) = save_change(&proposal) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(proposal)))
}

/// POST /api/changes/{id}/apply - 변경 적용
pub async fn apply_change_handler(
    Path(id): Path<String>,
    Json(req): Json<ApplyRequest>,
) -> Result<Json<ApiResponse<ApplyResult>>, StatusCode> {
    let mut proposal = match load_change(&id) {
        Ok(p) => p,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    // 상태 확인
    if proposal.status != ChangeStatus::Approved && !req.force {
        return Ok(Json(ApiResponse::err(&format!(
            "approved 상태에서만 적용할 수 있습니다 (현재: {})",
            proposal.status.as_str()
        ))));
    }

    let mut applied_files = Vec::new();
    let mut errors = Vec::new();

    for delta in &proposal.deltas {
        let file_path_result = if req.dry_run {
            delta_file_path(&delta.spec_id, &delta.file_path)
        } else {
            safe_delta_apply_path(&delta.spec_id, &delta.file_path)
        };
        let file_path = match file_path_result {
            Ok(path) => path,
            Err(e) => {
                errors.push(format!("{}: {}", delta.file_path, e));
                continue;
            }
        };

        if req.dry_run {
            applied_files.push(delta.file_path.clone());
            continue;
        }

        // 델타 적용
        match delta.delta_type {
            crate::commands::change::types::DeltaType::Added
            | crate::commands::change::types::DeltaType::Modified => {
                if let Some(ref content) = delta.after {
                    if let Some(parent) = file_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&file_path, content) {
                        Ok(_) => applied_files.push(delta.file_path.clone()),
                        Err(e) => errors.push(format!("{}: {}", delta.file_path, e)),
                    }
                }
            }
            crate::commands::change::types::DeltaType::Removed => {
                if file_path.exists() {
                    match std::fs::remove_file(&file_path) {
                        Ok(_) => applied_files.push(delta.file_path.clone()),
                        Err(e) => errors.push(format!("{}: {}", delta.file_path, e)),
                    }
                }
            }
        }
    }

    // 상태 변경
    if !req.dry_run && errors.is_empty() {
        let _ = proposal.set_status(ChangeStatus::Applied, Some("변경 적용됨".to_string()));
        let _ = save_change(&proposal);
    }

    Ok(Json(ApiResponse::ok(ApplyResult {
        dry_run: req.dry_run,
        applied_files,
        errors,
        new_status: proposal.status.as_str().to_string(),
    })))
}

/// 적용 결과
#[derive(Serialize)]
pub struct ApplyResult {
    pub dry_run: bool,
    pub applied_files: Vec<String>,
    pub errors: Vec<String>,
    pub new_status: String,
}

/// POST /api/changes/{id}/archive - 아카이브
pub async fn archive_change_handler(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let mut proposal = match load_change(&id) {
        Ok(p) => p,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    // 상태 확인
    let allowed_statuses = [
        ChangeStatus::Applied,
        ChangeStatus::Rejected,
        ChangeStatus::Approved,
    ];

    if !allowed_statuses.contains(&proposal.status) {
        return Ok(Json(ApiResponse::err(&format!(
            "applied, rejected, approved 상태에서만 아카이브할 수 있습니다 (현재: {})",
            proposal.status.as_str()
        ))));
    }

    // 상태 변경
    if let Err(e) = proposal.set_status(ChangeStatus::Archived, Some("아카이브됨".to_string()))
    {
        return Ok(Json(ApiResponse::err(&e)));
    }

    // 저장
    if let Err(e) = save_change(&proposal) {
        return Ok(Json(ApiResponse::err(&e)));
    }

    Ok(Json(ApiResponse::ok(())))
}

/// GET /api/changes/{id}/diff - 차이 보기
pub async fn change_diff_handler(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<DiffResponse>>, StatusCode> {
    let proposal = match load_change(&id) {
        Ok(p) => p,
        Err(e) => return Ok(Json(ApiResponse::err(&e))),
    };

    let diffs: Vec<DiffItem> = proposal
        .deltas
        .iter()
        .map(|d| DiffItem {
            delta_type: match d.delta_type {
                crate::commands::change::types::DeltaType::Added => "added".to_string(),
                crate::commands::change::types::DeltaType::Modified => "modified".to_string(),
                crate::commands::change::types::DeltaType::Removed => "removed".to_string(),
            },
            spec_id: d.spec_id.clone(),
            file_path: d.file_path.clone(),
            before: d.before.clone(),
            after: d.after.clone(),
        })
        .collect();

    Ok(Json(ApiResponse::ok(DiffResponse {
        id: proposal.id,
        total_changes: diffs.len(),
        diffs,
    })))
}

/// Diff 응답
#[derive(Serialize)]
pub struct DiffResponse {
    pub id: String,
    pub total_changes: usize,
    pub diffs: Vec<DiffItem>,
}

/// Diff 항목
#[derive(Serialize)]
pub struct DiffItem {
    pub delta_type: String,
    pub spec_id: String,
    pub file_path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}
