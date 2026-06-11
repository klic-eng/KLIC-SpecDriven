//! HADA API 핸들러
//!
//! 인지적 사고 검토 시스템 API

use axum::{extract::Path, http::StatusCode, response::Json};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path as FsPath, PathBuf};

use crate::commands::web::helpers::is_safe_spec_id;
use crate::gido_paths::hada_reviews_dir;

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewTarget {
    #[serde(rename = "type", default = "default_target_type")]
    pub target_type: String,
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

fn default_target_type() -> String {
    "spec".to_string()
}

fn review_file_path(reviews_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(reviews_dir.join(format!("{}.json", id)))
}

fn existing_reviews_dir_path(reviews_dir: &FsPath) -> Result<Option<PathBuf>, StatusCode> {
    if !path_exists_no_follow(reviews_dir) {
        return Ok(None);
    }
    if !is_real_dir(reviews_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(Some(reviews_dir.to_path_buf()))
}

fn writable_reviews_dir_path(reviews_dir: &FsPath) -> Result<PathBuf, StatusCode> {
    if path_exists_no_follow(reviews_dir) && !is_real_dir(reviews_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    fs::create_dir_all(reviews_dir).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !is_real_dir(reviews_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(reviews_dir.to_path_buf())
}

fn existing_review_file_path(reviews_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    let Some(reviews_dir) = existing_reviews_dir_path(reviews_dir)? else {
        return Err(StatusCode::NOT_FOUND);
    };

    let path = review_file_path(&reviews_dir, id)?;
    if !path_exists_no_follow(&path) {
        return Err(StatusCode::NOT_FOUND);
    }
    if !is_real_file(&path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(path)
}

fn writable_review_file_path(reviews_dir: &FsPath, id: &str) -> Result<PathBuf, StatusCode> {
    if !is_real_dir(reviews_dir) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let path = review_file_path(reviews_dir, id)?;
    if path_exists_no_follow(&path) && !is_real_file(&path) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(path)
}

fn path_exists_no_follow(path: &FsPath) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn is_real_file(path: &FsPath) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn is_real_dir(path: &FsPath) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_dir())
}

fn build_review(req: CreateReviewRequest) -> Result<HadaReview, StatusCode> {
    let target = target_from_request(&req)?;
    let task = req
        .task
        .as_deref()
        .map(str::trim)
        .filter(|task| !task.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("Review {}", target_label(&target)));

    let primary_option = ReviewOption {
        id: "balanced-incremental".to_string(),
        title: "Balanced incremental implementation".to_string(),
        description: format!(
            "Use a small, testable implementation path for `{}` while keeping risk controls visible.",
            task
        ),
        pros: vec![
            "Keeps scope reviewable".to_string(),
            "Supports test-first delivery".to_string(),
            "Leaves room for later 10X improvements".to_string(),
        ],
        cons: vec![
            "Does not maximize automation immediately".to_string(),
            "Requires follow-up review for larger redesigns".to_string(),
        ],
        from_agent: "paradox".to_string(),
    };

    let phases = vec![
        PhaseResult {
            phase: 1,
            agents: vec![
                "inverter".to_string(),
                "reducer".to_string(),
                "moonshoter".to_string(),
            ],
            options: vec![
                ReviewOption {
                    id: "risk-first".to_string(),
                    title: "Risk-first path".to_string(),
                    description: format!("Identify failure modes before implementing `{}`.", task),
                    pros: vec!["Reduces hidden regressions".to_string()],
                    cons: vec!["May delay visible progress".to_string()],
                    from_agent: "inverter".to_string(),
                },
                ReviewOption {
                    id: "first-principles".to_string(),
                    title: "First-principles path".to_string(),
                    description: format!("Break `{}` into the smallest validated units.", task),
                    pros: vec!["Clarifies dependencies".to_string()],
                    cons: vec!["Can miss product-level leverage".to_string()],
                    from_agent: "reducer".to_string(),
                },
                ReviewOption {
                    id: "ten-x".to_string(),
                    title: "10X leverage path".to_string(),
                    description: format!("Look for reusable automation around `{}`.", task),
                    pros: vec!["Creates reusable leverage".to_string()],
                    cons: vec!["Higher implementation uncertainty".to_string()],
                    from_agent: "moonshoter".to_string(),
                },
            ],
        },
        PhaseResult {
            phase: 2,
            agents: vec!["governor".to_string()],
            options: vec![ReviewOption {
                id: "guarded-delivery".to_string(),
                title: "Guarded delivery".to_string(),
                description: "Apply TDD, scope, and security guardrails before merge.".to_string(),
                pros: vec!["Matches GIDO constitution".to_string()],
                cons: vec!["Requires explicit validation steps".to_string()],
                from_agent: "governor".to_string(),
            }],
        },
        PhaseResult {
            phase: 3,
            agents: vec!["paradox".to_string()],
            options: vec![primary_option.clone()],
        },
    ];

    Ok(HadaReview {
        id: format!("hada-{}", uuid::Uuid::new_v4()),
        target,
        phases,
        final_selection: Some(Selection {
            option_id: primary_option.id,
            reason: "Balances risk reduction, minimal scope, and future leverage.".to_string(),
        }),
        guardrail: Some(GuardrailResult {
            passed: true,
            score: 0.82,
            blockers: vec![],
            recommendations: vec![
                "Write or update tests before production changes.".to_string(),
                "Keep implementation scoped to the reviewed target.".to_string(),
                "Re-run HADA if scope expands materially.".to_string(),
            ],
            principle_scores: vec![
                PrincipleScore {
                    principle: "K-TDD-001".to_string(),
                    score: 0.85,
                    status_str: "pass".to_string(),
                },
                PrincipleScore {
                    principle: "K-SPEC-001".to_string(),
                    score: 0.8,
                    status_str: "pass".to_string(),
                },
                PrincipleScore {
                    principle: "K-SEC-001".to_string(),
                    score: 0.8,
                    status_str: "pass".to_string(),
                },
            ],
        }),
        timestamp: Utc::now().to_rfc3339(),
        retry_count: 0,
    })
}

fn target_from_request(req: &CreateReviewRequest) -> Result<ReviewTarget, StatusCode> {
    match req.target_type.as_str() {
        "spec" => {
            let spec_name = req
                .spec_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .ok_or(StatusCode::BAD_REQUEST)?;

            if !is_safe_spec_id(spec_name) {
                return Err(StatusCode::BAD_REQUEST);
            }

            Ok(ReviewTarget {
                target_type: "spec".to_string(),
                spec_name: Some(spec_name.to_string()),
                code_paths: None,
            })
        }
        "code" => {
            let code_paths: Vec<String> = req
                .code_paths
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(|path| path.trim().to_string())
                .filter(|path| !path.is_empty())
                .collect();

            if code_paths.is_empty() {
                return Err(StatusCode::BAD_REQUEST);
            }
            if code_paths.iter().any(|path| !is_safe_code_path(path)) {
                return Err(StatusCode::BAD_REQUEST);
            }

            Ok(ReviewTarget {
                target_type: "code".to_string(),
                spec_name: None,
                code_paths: Some(code_paths),
            })
        }
        _ => Err(StatusCode::BAD_REQUEST),
    }
}

fn is_safe_code_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains('\\')
        && FsPath::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn target_label(target: &ReviewTarget) -> String {
    match target.target_type.as_str() {
        "spec" => target
            .spec_name
            .as_deref()
            .unwrap_or("selected spec")
            .to_string(),
        "code" => target
            .code_paths
            .as_ref()
            .and_then(|paths| paths.first())
            .cloned()
            .unwrap_or_else(|| "selected code".to_string()),
        _ => "selected target".to_string(),
    }
}

fn save_review(review: &HadaReview) -> Result<(), StatusCode> {
    let reviews_dir = writable_reviews_dir_path(&hada_reviews_dir())?;
    let path = writable_review_file_path(&reviews_dir, &review.id)?;
    let content =
        serde_json::to_string_pretty(review).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    fs::write(path, content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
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

    #[cfg(unix)]
    #[test]
    fn existing_reviews_dir_path_rejects_symlinked_dirs() {
        let dir = tempfile::tempdir().expect("reviews root");
        let outside = tempfile::tempdir().expect("outside dir");
        let link = dir.path().join("hada");
        std::os::unix::fs::symlink(outside.path(), &link).expect("reviews dir symlink");

        assert_eq!(
            existing_reviews_dir_path(&link).expect_err("symlinked reviews dir must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn existing_review_file_path_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("reviews dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("review-123.json"))
            .expect("review symlink");

        assert_eq!(
            existing_review_file_path(dir.path(), "review-123")
                .expect_err("symlinked review file must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[cfg(unix)]
    #[test]
    fn writable_review_file_path_rejects_symlinked_files() {
        let dir = tempfile::tempdir().expect("reviews dir");
        let outside = tempfile::NamedTempFile::new().expect("outside file");
        std::os::unix::fs::symlink(outside.path(), dir.path().join("review-123.json"))
            .expect("review symlink");

        assert_eq!(
            writable_review_file_path(dir.path(), "review-123")
                .expect_err("symlinked review file must be rejected"),
            StatusCode::BAD_REQUEST
        );
    }

    #[test]
    fn build_review_creates_spec_review_with_target_type() {
        let review = build_review(CreateReviewRequest {
            target_type: "spec".to_string(),
            spec_name: Some("auth-flow".to_string()),
            code_paths: None,
            task: Some("Review auth".to_string()),
        })
        .expect("spec review should be built");

        assert_eq!(review.target.target_type, "spec");
        assert_eq!(review.target.spec_name.as_deref(), Some("auth-flow"));
        assert_eq!(review.phases.len(), 3);
        assert!(review.final_selection.is_some());
        assert!(review
            .guardrail
            .as_ref()
            .is_some_and(|guardrail| guardrail.passed));
    }

    #[test]
    fn build_review_creates_code_review_with_trimmed_paths() {
        let review = build_review(CreateReviewRequest {
            target_type: "code".to_string(),
            spec_name: None,
            code_paths: Some(vec![" src/main.rs ".to_string(), " ".to_string()]),
            task: None,
        })
        .expect("code review should be built");

        assert_eq!(review.target.target_type, "code");
        assert_eq!(
            review.target.code_paths.as_deref(),
            Some(&["src/main.rs".to_string()][..])
        );
    }

    #[test]
    fn build_review_rejects_invalid_target() {
        let err = build_review(CreateReviewRequest {
            target_type: "spec".to_string(),
            spec_name: Some(" ".to_string()),
            code_paths: None,
            task: None,
        })
        .expect_err("empty spec name should be rejected");

        assert_eq!(err, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn build_review_rejects_unsafe_spec_target() {
        let err = build_review(CreateReviewRequest {
            target_type: "spec".to_string(),
            spec_name: Some("../auth".to_string()),
            code_paths: None,
            task: None,
        })
        .expect_err("path traversal spec name should be rejected");

        assert_eq!(err, StatusCode::BAD_REQUEST);
    }

    #[test]
    fn build_review_rejects_unsafe_code_paths() {
        for unsafe_path in ["../src/main.rs", "/tmp/main.rs", r"src\main.rs"] {
            let err = build_review(CreateReviewRequest {
                target_type: "code".to_string(),
                spec_name: None,
                code_paths: Some(vec![unsafe_path.to_string()]),
                task: None,
            })
            .expect_err("unsafe code path should be rejected");

            assert_eq!(err, StatusCode::BAD_REQUEST);
        }
    }

    #[tokio::test]
    async fn execute_agent_handler_returns_known_agent_response() {
        let response = execute_agent_handler(Json(AgentRequest {
            agent: "inverter".to_string(),
            task: "Review auth".to_string(),
            context: None,
        }))
        .await
        .expect("known agent should succeed")
        .0;

        assert_eq!(response.agent, "inverter");
        assert_eq!(response.emoji, "🛡️");
        assert!(response.result.risks.is_some());
    }

    #[tokio::test]
    async fn execute_agent_handler_rejects_unknown_agent() {
        let err = execute_agent_handler(Json(AgentRequest {
            agent: "unknown".to_string(),
            task: "Review auth".to_string(),
            context: None,
        }))
        .await
        .expect_err("unknown agent should be rejected");

        assert_eq!(err, StatusCode::BAD_REQUEST);
    }
}

fn load_review(id: &str) -> Result<HadaReview, StatusCode> {
    let reviews_dir = hada_reviews_dir();
    let review_path = existing_review_file_path(&reviews_dir, id)?;

    let content =
        fs::read_to_string(&review_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn list_all_reviews() -> Vec<HadaReview> {
    let Some(reviews_dir) = existing_reviews_dir_path(&hada_reviews_dir()).unwrap_or_default()
    else {
        return Vec::new();
    };

    fs::read_dir(&reviews_dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            if !entry.file_type().is_ok_and(|file_type| file_type.is_file()) {
                return None;
            }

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

/// 새 리뷰 생성
pub async fn create_review_handler(
    Json(req): Json<CreateReviewRequest>,
) -> Result<Json<HadaReview>, StatusCode> {
    let review = build_review(req)?;
    save_review(&review)?;

    Ok(Json(review))
}

/// 단일 에이전트 실행
pub async fn execute_agent_handler(
    Json(req): Json<AgentRequest>,
) -> Result<Json<AgentResponse>, StatusCode> {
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
        _ => return Err(StatusCode::BAD_REQUEST),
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
    let review_path = existing_review_file_path(&reviews_dir, &id)?;

    fs::remove_file(&review_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
}
