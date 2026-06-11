//! 기획 세션 핸들러
//!
//! 기획 세션 관리 (CRUD)

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::path::{Path as FsPath, PathBuf};

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Serialize)]
pub struct PlanResponse {
    pub sessions: Vec<PlanSession>,
    pub total_sessions: u32,
}

#[derive(Serialize)]
pub struct PlanSession {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub status: String,
    pub progress: u32,
}

#[derive(Deserialize)]
pub struct CreatePlanSessionRequest {
    pub name: String,
    pub project_type: String, // "new" | "legacy"
}

#[derive(Deserialize)]
pub struct UpdatePlanSessionRequest {
    pub name: Option<String>,
    pub status: Option<String>,
    pub answers: Option<std::collections::HashMap<String, String>>,
}

#[derive(Serialize)]
pub struct PlanMutationResponse {
    pub success: bool,
    pub session_id: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct PlanSessionDetail {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub status: String,
    pub progress: u32,
    pub project_type: String,
    pub answers: std::collections::HashMap<String, String>,
}

// ═══════════════════════════════════════════════════════════════════════════
// 헬퍼 함수
// ═══════════════════════════════════════════════════════════════════════════

// 세션 저장 디렉토리 찾기
fn find_sessions_dir() -> Option<std::path::PathBuf> {
    let sessions = crate::gido_paths::sessions_dir();
    if path_exists_no_follow(&sessions) {
        return is_real_dir(&sessions).then_some(sessions);
    }

    // 디렉토리 생성
    let _ = std::fs::create_dir_all(&sessions);
    is_real_dir(&sessions).then_some(sessions)
}

/// 세션 JSON에서 진행률을 계산
fn calc_progress(session: &serde_json::Value) -> u32 {
    let answered = session
        .get("answers")
        .and_then(|a| a.as_object())
        .map(|a| a.len() as u32)
        .unwrap_or(0);
    let total = session
        .get("total_steps")
        .and_then(|v| v.as_u64())
        .unwrap_or(1) as u32;
    if total == 0 {
        0
    } else {
        ((answered as f64 / total as f64) * 100.0).min(100.0) as u32
    }
}

fn session_to_pretty_json(session: &serde_json::Value) -> Result<String, String> {
    serde_json::to_string_pretty(session)
        .map_err(|e| format!("Session serialization failed: {}", e))
}

fn answers_to_value(
    answers: std::collections::HashMap<String, String>,
) -> Result<serde_json::Value, String> {
    serde_json::to_value(answers).map_err(|e| format!("Answers serialization failed: {}", e))
}

fn session_file_path(sessions_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    let is_safe_id = !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
    if !is_safe_id {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(sessions_dir.join(format!("{}.json", id)))
}

fn existing_session_file_path(sessions_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    if !is_real_dir(sessions_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = session_file_path(sessions_dir, id)?;
    if !path_exists_no_follow(&path) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_file(&path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(path)
}

fn writable_session_file_path(sessions_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    if !is_real_dir(sessions_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = session_file_path(sessions_dir, id)?;
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(path)
}

fn path_exists_no_follow(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &FsPath) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_to_pretty_json_serializes_session() {
        let session = serde_json::json!({
            "id": "plan-1",
            "answers": {}
        });

        let json = session_to_pretty_json(&session).expect("session should serialize");

        assert!(json.contains("\"plan-1\""));
        assert!(json.contains("\"answers\""));
    }

    #[test]
    fn answers_to_value_serializes_map() {
        let answers = std::collections::HashMap::from([("goal".to_string(), "ship".to_string())]);

        let value = answers_to_value(answers).expect("answers should serialize");

        assert_eq!(value["goal"], "ship");
    }

    #[test]
    fn session_file_path_rejects_path_traversal_ids() {
        let base = std::path::Path::new("/tmp/sessions");

        assert!(session_file_path(base, "../outside").is_err());
        assert!(session_file_path(base, "nested/session").is_err());
        assert!(session_file_path(base, r"nested\session").is_err());
    }

    #[test]
    fn session_file_path_accepts_plain_ids() {
        let base = std::path::Path::new("/tmp/sessions");

        let path = session_file_path(base, "plan-123").expect("plain id should be accepted");

        assert_eq!(path, base.join("plan-123.json"));
    }

    #[cfg(unix)]
    #[test]
    fn existing_session_file_path_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("sessions dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("plan-123.json"))
            .expect("session symlink");

        assert_eq!(
            existing_session_file_path(dir.path(), "plan-123")
                .expect_err("symlinked session must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn writable_session_file_path_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("sessions dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("plan-123.json"))
            .expect("session symlink");

        assert_eq!(
            writable_session_file_path(dir.path(), "plan-123")
                .expect_err("symlinked session must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 핸들러
// ═══════════════════════════════════════════════════════════════════════════

pub async fn plan_handler() -> Json<PlanResponse> {
    // 세션 디렉토리에서 실제 세션 로드
    let mut sessions = Vec::new();

    if let Some(sessions_dir) = find_sessions_dir() {
        if let Ok(entries) = std::fs::read_dir(&sessions_dir) {
            for entry in entries.flatten() {
                if entry.file_type().is_ok_and(|file_type| file_type.is_file())
                    && entry.path().extension().is_some_and(|e| e == "json")
                {
                    if let Ok(content) = std::fs::read_to_string(entry.path()) {
                        if let Ok(session) = serde_json::from_str::<serde_json::Value>(&content) {
                            sessions.push(PlanSession {
                                id: session
                                    .get("id")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                                name: session
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("Untitled")
                                    .to_string(),
                                created_at: session
                                    .get("created_at")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                                status: session
                                    .get("status")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("draft")
                                    .to_string(),
                                progress: calc_progress(&session),
                            });
                        }
                    }
                }
            }
        }
    }

    Json(PlanResponse {
        total_sessions: sessions.len() as u32,
        sessions,
    })
}

pub async fn plan_session_detail_handler(
    Path(id): Path<String>,
) -> Result<Json<PlanSessionDetail>, StatusCode> {
    let sessions_dir = find_sessions_dir().ok_or(StatusCode::NOT_FOUND)?;
    let session_path = existing_session_file_path(&sessions_dir, &id)?;

    let content =
        std::fs::read_to_string(&session_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let session: serde_json::Value =
        serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let answers: std::collections::HashMap<String, String> = session
        .get("answers")
        .and_then(|a| serde_json::from_value(a.clone()).ok())
        .unwrap_or_default();

    Ok(Json(PlanSessionDetail {
        id: session
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or(&id)
            .to_string(),
        name: session
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled")
            .to_string(),
        created_at: session
            .get("created_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        status: session
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("draft")
            .to_string(),
        progress: calc_progress(&session),
        project_type: session
            .get("project_type")
            .and_then(|v| v.as_str())
            .unwrap_or("new")
            .to_string(),
        answers,
    }))
}

pub async fn create_plan_session_handler(
    Json(payload): Json<CreatePlanSessionRequest>,
) -> Result<Json<PlanMutationResponse>, StatusCode> {
    let sessions_dir = find_sessions_dir().ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    // 디렉토리 생성
    std::fs::create_dir_all(&sessions_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 새 ID 생성
    let id = format!("plan-{}", chrono::Utc::now().timestamp_millis());

    let session = serde_json::json!({
        "id": id,
        "name": payload.name,
        "project_type": payload.project_type,
        "created_at": chrono::Local::now().format("%Y-%m-%d").to_string(),
        "status": "draft",
        "answers": {}
    });

    let session_path = writable_session_file_path(&sessions_dir, &id)?;
    std::fs::write(
        &session_path,
        session_to_pretty_json(&session).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PlanMutationResponse {
        success: true,
        session_id: id,
        message: "기획 세션이 생성되었습니다".to_string(),
    }))
}

pub async fn update_plan_session_handler(
    Path(id): Path<String>,
    Json(payload): Json<UpdatePlanSessionRequest>,
) -> Result<Json<PlanMutationResponse>, StatusCode> {
    let sessions_dir = find_sessions_dir().ok_or(StatusCode::NOT_FOUND)?;
    let session_path = existing_session_file_path(&sessions_dir, &id)?;

    let content =
        std::fs::read_to_string(&session_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut session: serde_json::Value =
        serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 업데이트
    if let Some(name) = payload.name {
        session["name"] = serde_json::json!(name);
    }
    if let Some(status) = payload.status {
        session["status"] = serde_json::json!(status);
    }
    if let Some(answers) = payload.answers {
        let existing = session
            .get("answers")
            .cloned()
            .unwrap_or(serde_json::json!({}));
        let mut merged: std::collections::HashMap<String, String> =
            serde_json::from_value(existing).unwrap_or_default();
        merged.extend(answers);
        session["answers"] =
            answers_to_value(merged).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    std::fs::write(
        &session_path,
        session_to_pretty_json(&session).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PlanMutationResponse {
        success: true,
        session_id: id,
        message: "기획 세션이 수정되었습니다".to_string(),
    }))
}

pub async fn delete_plan_session_handler(
    Path(id): Path<String>,
) -> Result<Json<PlanMutationResponse>, StatusCode> {
    let sessions_dir = find_sessions_dir().ok_or(StatusCode::NOT_FOUND)?;
    let session_path = existing_session_file_path(&sessions_dir, &id)?;

    std::fs::remove_file(&session_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PlanMutationResponse {
        success: true,
        session_id: id,
        message: "기획 세션이 삭제되었습니다".to_string(),
    }))
}
