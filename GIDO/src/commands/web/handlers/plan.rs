//! 기획 세션 핸들러
//!
//! 21 질문 기획 세션 관리 (CRUD)

use axum::{extract::Path, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};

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
    pub questions_answered: u32,
    pub total_questions: u32,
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
    pub current_question: Option<u32>,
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
    pub questions_answered: u32,
    pub total_questions: u32,
    pub project_type: String,
    pub current_question: u32,
    pub answers: std::collections::HashMap<String, String>,
    pub questions: Vec<PlanQuestion>,
}

#[derive(Serialize)]
pub struct PlanQuestion {
    pub number: u32,
    pub category: String,
    pub question_ko: String,
    pub question_en: String,
    pub hint: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════════
// 헬퍼 함수
// ═══════════════════════════════════════════════════════════════════════════

// 세션 저장 디렉토리 찾기
fn find_sessions_dir() -> Option<std::path::PathBuf> {
    let sessions = crate::gido_paths::sessions_dir();
    if sessions.exists() {
        return Some(sessions);
    }

    // 디렉토리 생성
    let _ = std::fs::create_dir_all(&sessions);
    Some(sessions)
}

// 21 질문 목록 (GIDO Plan)
pub fn get_plan_questions() -> Vec<PlanQuestion> {
    vec![
        PlanQuestion {
            number: 1,
            category: "기본 정보".to_string(),
            question_ko: "프로젝트 이름은 무엇인가요?".to_string(),
            question_en: "What is the project name?".to_string(),
            hint: Some("간결하고 기억하기 쉬운 이름을 추천합니다".to_string()),
        },
        PlanQuestion {
            number: 2,
            category: "기본 정보".to_string(),
            question_ko: "프로젝트의 한 줄 설명은?".to_string(),
            question_en: "One-line description?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 3,
            category: "기본 정보".to_string(),
            question_ko: "주요 타겟 사용자는 누구인가요?".to_string(),
            question_en: "Who is the target user?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 4,
            category: "핵심 기능".to_string(),
            question_ko: "MVP에 반드시 포함되어야 할 핵심 기능 3가지는?".to_string(),
            question_en: "What are the 3 must-have MVP features?".to_string(),
            hint: Some("가장 중요한 기능만 선택하세요".to_string()),
        },
        PlanQuestion {
            number: 5,
            category: "핵심 기능".to_string(),
            question_ko: "각 기능의 우선순위를 정해주세요".to_string(),
            question_en: "Prioritize each feature".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 6,
            category: "핵심 기능".to_string(),
            question_ko: "사용자의 주요 워크플로우를 설명해주세요".to_string(),
            question_en: "Describe the main user workflow".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 7,
            category: "기술 스택".to_string(),
            question_ko: "선호하는 프론트엔드 기술은?".to_string(),
            question_en: "Preferred frontend technology?".to_string(),
            hint: Some("React, Vue, Svelte 등".to_string()),
        },
        PlanQuestion {
            number: 8,
            category: "기술 스택".to_string(),
            question_ko: "선호하는 백엔드 기술은?".to_string(),
            question_en: "Preferred backend technology?".to_string(),
            hint: Some("Node.js, Python, Rust 등".to_string()),
        },
        PlanQuestion {
            number: 9,
            category: "기술 스택".to_string(),
            question_ko: "데이터베이스 요구사항은?".to_string(),
            question_en: "Database requirements?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 10,
            category: "비기능 요구사항".to_string(),
            question_ko: "예상 동시 사용자 수는?".to_string(),
            question_en: "Expected concurrent users?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 11,
            category: "비기능 요구사항".to_string(),
            question_ko: "성능 요구사항 (응답 시간 등)은?".to_string(),
            question_en: "Performance requirements?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 12,
            category: "비기능 요구사항".to_string(),
            question_ko: "보안 요구사항은?".to_string(),
            question_en: "Security requirements?".to_string(),
            hint: Some("인증, 권한, 암호화 등".to_string()),
        },
        PlanQuestion {
            number: 13,
            category: "제약 조건".to_string(),
            question_ko: "예산 범위는?".to_string(),
            question_en: "Budget range?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 14,
            category: "제약 조건".to_string(),
            question_ko: "목표 출시일은?".to_string(),
            question_en: "Target launch date?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 15,
            category: "제약 조건".to_string(),
            question_ko: "팀 구성은?".to_string(),
            question_en: "Team composition?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 16,
            category: "통합".to_string(),
            question_ko: "외부 서비스 연동이 필요한가요?".to_string(),
            question_en: "External service integrations needed?".to_string(),
            hint: Some("결제, 이메일, SMS 등".to_string()),
        },
        PlanQuestion {
            number: 17,
            category: "통합".to_string(),
            question_ko: "기존 시스템과의 연동은?".to_string(),
            question_en: "Legacy system integration?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 18,
            category: "품질".to_string(),
            question_ko: "테스트 전략은?".to_string(),
            question_en: "Testing strategy?".to_string(),
            hint: Some("단위, 통합, E2E 테스트".to_string()),
        },
        PlanQuestion {
            number: 19,
            category: "품질".to_string(),
            question_ko: "CI/CD 요구사항은?".to_string(),
            question_en: "CI/CD requirements?".to_string(),
            hint: None,
        },
        PlanQuestion {
            number: 20,
            category: "운영".to_string(),
            question_ko: "호스팅 환경은?".to_string(),
            question_en: "Hosting environment?".to_string(),
            hint: Some("클라우드, 온프레미스 등".to_string()),
        },
        PlanQuestion {
            number: 21,
            category: "운영".to_string(),
            question_ko: "모니터링/로깅 요구사항은?".to_string(),
            question_en: "Monitoring/logging requirements?".to_string(),
            hint: None,
        },
    ]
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
                if entry.path().extension().is_some_and(|e| e == "json") {
                    if let Ok(content) = std::fs::read_to_string(entry.path()) {
                        if let Ok(session) = serde_json::from_str::<serde_json::Value>(&content) {
                            let answered = session
                                .get("answers")
                                .and_then(|a| a.as_object())
                                .map(|a| a.len() as u32)
                                .unwrap_or(0);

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
                                progress: ((answered as f64 / 21.0) * 100.0) as u32,
                                questions_answered: answered,
                                total_questions: 21,
                            });
                        }
                    }
                }
            }
        }
    }

    // 데모 데이터 (세션이 없을 경우)
    if sessions.is_empty() {
        sessions = vec![
            PlanSession {
                id: "plan-001".to_string(),
                name: "Web Dashboard 기획".to_string(),
                created_at: "2026-01-25".to_string(),
                status: "completed".to_string(),
                progress: 100,
                questions_answered: 21,
                total_questions: 21,
            },
            PlanSession {
                id: "plan-002".to_string(),
                name: "CLI 도구 기획".to_string(),
                created_at: "2026-01-24".to_string(),
                status: "completed".to_string(),
                progress: 100,
                questions_answered: 21,
                total_questions: 21,
            },
        ];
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
    let session_path = sessions_dir.join(format!("{}.json", id));

    if !session_path.exists() {
        // 데모 데이터 반환
        if id == "plan-001" || id == "plan-002" {
            return Ok(Json(PlanSessionDetail {
                id: id.clone(),
                name: if id == "plan-001" {
                    "Web Dashboard 기획"
                } else {
                    "CLI 도구 기획"
                }
                .to_string(),
                created_at: "2026-01-25".to_string(),
                status: "completed".to_string(),
                progress: 100,
                questions_answered: 21,
                total_questions: 21,
                project_type: "new".to_string(),
                current_question: 21,
                answers: std::collections::HashMap::new(),
                questions: get_plan_questions(),
            }));
        }
        return Err(StatusCode::NOT_FOUND);
    }

    let content =
        std::fs::read_to_string(&session_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let session: serde_json::Value =
        serde_json::from_str(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let answers: std::collections::HashMap<String, String> = session
        .get("answers")
        .and_then(|a| serde_json::from_value(a.clone()).ok())
        .unwrap_or_default();

    let answered = answers.len() as u32;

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
        progress: ((answered as f64 / 21.0) * 100.0) as u32,
        questions_answered: answered,
        total_questions: 21,
        project_type: session
            .get("project_type")
            .and_then(|v| v.as_str())
            .unwrap_or("new")
            .to_string(),
        current_question: session
            .get("current_question")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32,
        answers,
        questions: get_plan_questions(),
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
        "current_question": 1,
        "answers": {}
    });

    let session_path = sessions_dir.join(format!("{}.json", id));
    std::fs::write(
        &session_path,
        serde_json::to_string_pretty(&session).unwrap(),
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
    let session_path = sessions_dir.join(format!("{}.json", id));

    if !session_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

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
    if let Some(current_question) = payload.current_question {
        session["current_question"] = serde_json::json!(current_question);
    }
    if let Some(answers) = payload.answers {
        let existing = session
            .get("answers")
            .cloned()
            .unwrap_or(serde_json::json!({}));
        let mut merged: std::collections::HashMap<String, String> =
            serde_json::from_value(existing).unwrap_or_default();
        merged.extend(answers);
        session["answers"] = serde_json::to_value(merged).unwrap();
    }

    std::fs::write(
        &session_path,
        serde_json::to_string_pretty(&session).unwrap(),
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
    let session_path = sessions_dir.join(format!("{}.json", id));

    if !session_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    std::fs::remove_file(&session_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PlanMutationResponse {
        success: true,
        session_id: id,
        message: "기획 세션이 삭제되었습니다".to_string(),
    }))
}
