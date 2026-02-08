//! GIDO Assistant API 핸들러
//!
//! 비개발자를 위한 자연어 인터페이스 API

use axum::{
    response::{Json, IntoResponse},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;

use crate::assistant::{
    GidoAssistant, AssistantRequest,
    MessageRole,
    context::SessionManager,
};

// 전역 세션 관리자
static SESSION_MANAGER: LazyLock<Arc<RwLock<SessionManager>>> = LazyLock::new(|| {
    Arc::new(RwLock::new(SessionManager::new(3600))) // 1시간 타임아웃
});

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

/// 채팅 요청
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub session_id: String,
    pub spec_id: String,
    pub message: String,
}

/// 채팅 응답
#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub success: bool,
    pub message: String,
    pub intent: Option<String>,
    pub tool_used: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// 세션 정보 응답
#[derive(Debug, Serialize)]
pub struct SessionInfoResponse {
    pub session_id: String,
    pub spec_id: String,
    pub message_count: usize,
    pub created_at: String,
    pub last_activity: String,
}

/// 대화 히스토리 응답
#[derive(Debug, Serialize)]
pub struct HistoryResponse {
    pub session_id: String,
    pub messages: Vec<MessageDto>,
}

#[derive(Debug, Serialize)]
pub struct MessageDto {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

/// LLM 상태 응답
#[derive(Debug, Serialize)]
pub struct LlmStatus {
    pub online: bool,
    pub provider: Option<String>,
    pub model: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════════
// 핸들러
// ═══════════════════════════════════════════════════════════════════════════

/// POST /api/assistant/chat - 채팅 메시지 전송
pub async fn assistant_chat_handler(
    Json(req): Json<ChatRequest>,
) -> impl IntoResponse {
    use crate::assistant::{Intent, GidoAssistant};

    // 세션 관리자에서 컨텍스트 가져오기/생성
    let manager = SESSION_MANAGER.read().await;
    let mut context = manager.get_or_create(&req.session_id, &req.spec_id);
    drop(manager); // 읽기 락 해제

    // Assistant 실행
    let assistant = GidoAssistant::new();

    // 의도 분류
    let intent = assistant.classify_intent(&req.message, &context);

    // HADA Think는 async로 직접 처리 (LLM 호출 지원)
    let response = if intent == Intent::HadaThink {
        // 현재 메시지 저장
        context.add_message(crate::assistant::Message {
            role: crate::assistant::MessageRole::User,
            content: req.message.clone(),
            timestamp: chrono::Utc::now(),
        });
        context.set_current_message(&req.message);

        // 비동기 HADA Think 실행
        match crate::assistant::hada::HadaThinkExecutor::execute_async(&req.spec_id, &req.message).await {
            Ok(result) => {
                let output = format!(
                    "## 🧩 HADA Think 완료\n\n**과제:** {}\n\n{}",
                    result.task,
                    result.phases.iter()
                        .map(|p| format!("### {} {}\n\n{}", p.icon, p.name, p.content))
                        .collect::<Vec<_>>()
                        .join("\n\n")
                );

                crate::assistant::AssistantResponse {
                    message: output,
                    intent: Some("HadaThink".to_string()),
                    tool_used: Some("hada_think".to_string()),
                    data: Some(serde_json::json!({
                        "spec_id": req.spec_id,
                        "task": result.task,
                        "report_path": result.report_path,
                        "is_online": result.is_online,
                        "phases": result.phases.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
                    })),
                }
            },
            Err(e) => {
                crate::assistant::AssistantResponse {
                    message: format!("❌ HADA Think 실행 실패: {}", e),
                    intent: Some("Error".to_string()),
                    tool_used: Some("hada_think".to_string()),
                    data: None,
                }
            }
        }
    } else {
        // 다른 의도는 기존 sync 처리 사용
        let request = crate::assistant::AssistantRequest {
            session_id: req.session_id.clone(),
            spec_id: req.spec_id.clone(),
            message: req.message,
        };
        assistant.process(&request, &mut context)
    };

    // 어시스턴트 응답 저장
    context.add_message(crate::assistant::Message {
        role: crate::assistant::MessageRole::Assistant,
        content: response.message.clone(),
        timestamp: chrono::Utc::now(),
    });

    // 컨텍스트 업데이트
    let manager = SESSION_MANAGER.write().await;
    manager.update(context);
    drop(manager);

    Json(ChatResponse {
        success: true,
        message: response.message,
        intent: response.intent,
        tool_used: response.tool_used,
        data: response.data,
    })
}

/// GET /api/assistant/session/:session_id - 세션 정보 조회
pub async fn assistant_session_handler(
    axum::extract::Path(session_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let manager = SESSION_MANAGER.read().await;
    let context = manager.get_or_create(&session_id, "");

    Json(SessionInfoResponse {
        session_id: context.session_id.clone(),
        spec_id: context.spec_id.clone(),
        message_count: context.messages.len(),
        created_at: context.created_at.to_rfc3339(),
        last_activity: context.last_activity.to_rfc3339(),
    })
}

/// GET /api/assistant/history/:session_id - 대화 히스토리 조회
pub async fn assistant_history_handler(
    axum::extract::Path(session_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let manager = SESSION_MANAGER.read().await;
    let context = manager.get_or_create(&session_id, "");

    let messages: Vec<MessageDto> = context.messages.iter().map(|m| {
        MessageDto {
            role: match m.role {
                MessageRole::User => "user".to_string(),
                MessageRole::Assistant => "assistant".to_string(),
                MessageRole::System => "system".to_string(),
            },
            content: m.content.clone(),
            timestamp: m.timestamp.to_rfc3339(),
        }
    }).collect();

    Json(HistoryResponse {
        session_id: context.session_id.clone(),
        messages,
    })
}

/// DELETE /api/assistant/session/:session_id - 세션 삭제
pub async fn assistant_delete_session_handler(
    axum::extract::Path(session_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let manager = SESSION_MANAGER.write().await;
    manager.remove(&session_id);

    (StatusCode::OK, Json(serde_json::json!({
        "success": true,
        "message": "세션이 삭제되었습니다"
    })))
}

/// POST /api/assistant/clear/:session_id - 대화 히스토리 초기화
pub async fn assistant_clear_handler(
    axum::extract::Path(session_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let manager = SESSION_MANAGER.read().await;
    let mut context = manager.get_or_create(&session_id, "");
    drop(manager);

    context.clear_messages();

    let manager = SESSION_MANAGER.write().await;
    manager.update(context);

    (StatusCode::OK, Json(serde_json::json!({
        "success": true,
        "message": "대화 히스토리가 초기화되었습니다"
    })))
}

/// LLM 상태 확인
fn check_llm_status() -> LlmStatus {
    let provider = std::env::var("LLM_PROVIDER").ok();

    match provider.as_deref() {
        Some("zhipu") => {
            let has_key = std::env::var("ZHIPU_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("zhipu".to_string()),
                model: has_key.then(|| "glm-4.7".to_string()),
            }
        }
        Some("openai") => {
            let has_key = std::env::var("OPENAI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("openai".to_string()),
                model: has_key.then(|| "gpt-4".to_string()),
            }
        }
        Some("anthropic") => {
            let has_key = std::env::var("ANTHROPIC_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("anthropic".to_string()),
                model: has_key.then(|| "claude-3-5-sonnet".to_string()),
            }
        }
        Some("gemini") => {
            let has_key = std::env::var("GEMINI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .is_some();
            LlmStatus {
                online: has_key,
                provider: Some("gemini".to_string()),
                model: has_key.then(|| "gemini-2.0-flash".to_string()),
            }
        }
        _ => LlmStatus {
            online: false,
            provider: None,
            model: None,
        }
    }
}

/// GET /api/assistant/status - LLM 연결 상태 확인
pub async fn assistant_status_handler() -> impl IntoResponse {
    let status = check_llm_status();
    Json(status)
}
