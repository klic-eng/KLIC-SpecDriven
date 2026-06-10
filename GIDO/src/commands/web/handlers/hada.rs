//! HADA API 핸들러
//!
//! 인지적 사고 검토 시스템 API

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::fs;

use crate::gido_paths::hada_reviews_dir;

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewTarget {
    pub spec_name: Option<String>,
    pub code_paths: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewOption {
    pub id: String,
    pub title: String,
    pub description: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub from_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseResult {
    pub phase: u8,
    pub agents: Vec<String>,
    pub options: Vec<ReviewOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrincipleScore {
    pub principle: String,
    pub score: f64,
    #[serde(rename = "status")]
    pub status_str: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailResult {
    pub passed: bool,
    pub score: f64,
    pub blockers: Vec<String>,
    pub recommendations: Vec<String>,
    pub principle_scores: Vec<PrincipleScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
    pub option_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaReview {
    pub id: String,
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_selection: Option<Selection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guardrail: Option<GuardrailResult>,
    pub timestamp: String,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewListResponse {
    pub reviews: Vec<HadaReview>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateReviewRequest {
    pub target_type: String,
    pub spec_name: Option<String>,
    pub code_paths: Option<Vec<String>>,
    pub task: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AgentRequest {
    pub agent: String,
    pub task: String,
    #[serde(default)]
    pub context: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AgentResponse {
    pub agent: String,
    pub emoji: String,
    pub result: AgentResult,
}

#[derive(Debug, Serialize)]
pub struct AgentResult {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<ReviewOption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risks: Option<Vec<String>>,
}

// ═══════════════════════════════════════════════════════════════════════════
// 헬퍼 함수
// ═══════════════════════════════════════════════════════════════════════════

fn get_emoji_for_agent(agent: &str) -> &'static str {
    match agent {
        "inverter" => "🛡️",
        "reducer" => "⚡",
        "moonshoter" => "🚀",
        "governor" => "⚖️",
        "paradox" => "🧩",
        _ => "🤔",
    }
}

fn review_file_path(
    reviews_dir: &std::path::Path,
    id: &str,
) -> Result<std::path::PathBuf, StatusCode> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(reviews_dir.join(format!("{}.json", id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_file_path_rejects_path_traversal_ids() {
        let base = std::path::Path::new("/tmp/hada");

        assert!(review_file_path(base, "../outside").is_err());
        assert!(review_file_path(base, "nested/review").is_err());
        assert!(review_file_path(base, r"nested\review").is_err());
    }

    #[test]
    fn review_file_path_accepts_plain_ids() {
        let base = std::path::Path::new("/tmp/hada");

        let path = review_file_path(base, "review-123").expect("plain id should be accepted");

        assert_eq!(path, base.join("review-123.json"));
    }
}

fn load_review(id: &str) -> Result<HadaReview, StatusCode> {
    let reviews_dir = hada_reviews_dir();
    let review_path = review_file_path(&reviews_dir, id)?;

    if !review_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    let content =
        fs::read_to_string(&review_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn list_all_reviews() -> Vec<HadaReview> {
    let reviews_dir = hada_reviews_dir();

    if !reviews_dir.exists() {
        return Vec::new();
    }

    fs::read_dir(&reviews_dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                return None;
            }

            let content = fs::read_to_string(&path).ok()?;
            serde_json::from_str::<HadaReview>(&content).ok()
        })
        .collect()
}

// ═══════════════════════════════════════════════════════════════════════════
// API 핸들러
// ═══════════════════════════════════════════════════════════════════════════

/// 리뷰 목록 조회
pub async fn list_reviews_handler() -> Json<ReviewListResponse> {
    let reviews = list_all_reviews();
    let total = reviews.len();

    Json(ReviewListResponse { reviews, total })
}

/// 특정 리뷰 조회
pub async fn get_review_handler(Path(id): Path<String>) -> Result<Json<HadaReview>, StatusCode> {
    let review = load_review(&id)?;
    Ok(Json(review))
}

/// 새 리뷰 생성 (현재는 데모 응답)
pub async fn create_review_handler(
    Json(_req): Json<CreateReviewRequest>,
) -> Result<Json<HadaReview>, StatusCode> {
    // TODO: 실제 리뷰 생성 로직 구현
    // 현재는 데모용으로 응답
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// 단일 에이전트 실행
pub async fn execute_agent_handler(
    Json(req): Json<AgentRequest>,
) -> Result<Json<AgentResponse>, StatusCode> {
    // TODO: 실제 에이전트 실행 로직 구현
    // 현재는 데모용으로 응답

    let emoji = get_emoji_for_agent(&req.agent);

    let result = match req.agent.as_str() {
        "inverter" => AgentResult {
            content: format!(
                "🛡️ The Inverter: 역전 사고 분석\n\n과제: {}\n\n식별된 위험 요소:\n\
                - 구현 복잡도가 높음\n- 테스트 커버리지 부족 가능성\n- 성능 병목 예상",
                req.task
            ),
            risks: Some(vec![
                "구현 복잡도 높음".to_string(),
                "테스트 커버리지 부족".to_string(),
            ]),
            options: None,
        },
        "reducer" => AgentResult {
            content: format!(
                "⚡ The Reducer: 제1원리 분석\n\n과제: {}\n\n핵심 요소:\n\
                - 데이터 구조\n- 알고리즘 로직\n- 사용자 인터랙션",
                req.task
            ),
            options: None,
            risks: None,
        },
        "moonshoter" => AgentResult {
            content: format!(
                "🚀 The Moonshoter: 10X 사고\n\n과제: {}\n\n혁신적 접근:\n\
                - AI 기반 자동화\n- 실시간 피드백\n- 예측적 최적화",
                req.task
            ),
            options: None,
            risks: None,
        },
        "governor" => AgentResult {
            content: format!(
                "⚖️ The Governor: 원칙 관리\n\n과제: {}\n\n준수 원칙:\n\
                - K-TDD-001: 테스트 우선\n- K-SPEC-001: 스펙 준수\n- K-SEC-001: 보안 고려",
                req.task
            ),
            options: None,
            risks: None,
        },
        "paradox" => AgentResult {
            content: format!(
                "🧩 The Paradox: 종합 조율\n\n과제: {}\n\n추천 안:\n\
                보수적 접근과 혁신적 접근의 균형을 맞춘 점진적 구현",
                req.task
            ),
            options: None,
            risks: None,
        },
        _ => AgentResult {
            content: format!("알 수 없는 에이전트: {}", req.agent),
            options: None,
            risks: None,
        },
    };

    Ok(Json(AgentResponse {
        agent: req.agent,
        emoji: emoji.to_string(),
        result,
    }))
}

/// 리뷰 삭제
pub async fn delete_review_handler(Path(id): Path<String>) -> Result<StatusCode, StatusCode> {
    let reviews_dir = hada_reviews_dir();
    let review_path = review_file_path(&reviews_dir, &id)?;

    if !review_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    fs::remove_file(&review_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
}
