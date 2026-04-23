//! LLM 실행 핸들러
//!
//! LLM 명령어 실행 및 SSE 스트리밍 API

use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Json, Response, Sse},
};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::time::Duration;

use crate::llm::{CommandInfo, ExecuteRequest, LlmExecutor, SseEvent};

// ═══════════════════════════════════════════════════════════════════════════
// 타입 정의
// ═══════════════════════════════════════════════════════════════════════════

/// 명령어 목록 응답
#[derive(Serialize)]
pub struct CommandsResponse {
    pub commands: Vec<CommandInfo>,
}

/// 스펙 목록 응답
#[derive(Serialize)]
pub struct SpecsListResponse {
    pub specs: Vec<String>,
}

/// LLM 실행 쿼리 파라미터
#[derive(Deserialize)]
pub struct ExecuteQuery {
    pub command: String,
    pub spec_id: String,
    pub input: Option<String>,
    pub provider: Option<String>,
}

/// LLM Provider 정보 응답
#[derive(Serialize)]
pub struct ProvidersResponse {
    pub available: Vec<ProviderInfo>,
    pub current: Option<String>,
}

#[derive(Serialize)]
pub struct ProviderInfo {
    pub name: String,
    pub available: bool,
}

// ═══════════════════════════════════════════════════════════════════════════
// 핸들러
// ═══════════════════════════════════════════════════════════════════════════

/// GET /api/llm/commands - 사용 가능한 명령어 목록
pub async fn llm_commands_handler() -> impl IntoResponse {
    let executor = LlmExecutor::default();
    let commands = executor.list_commands();

    Json(CommandsResponse { commands })
}

/// GET /api/llm/specs - 사용 가능한 스펙 목록
pub async fn llm_specs_handler() -> impl IntoResponse {
    let executor = LlmExecutor::default();
    let specs = executor.list_specs();

    Json(SpecsListResponse { specs })
}

/// GET /api/llm/providers - LLM 제공자 목록
pub async fn llm_providers_handler() -> impl IntoResponse {
    use crate::llm::{LlmClient, LlmProvider};

    // spawn_blocking으로 감싸서 blocking 코드 실행
    let result = tokio::task::spawn_blocking(move || {
        let available_providers = LlmClient::available_providers();

        let providers: Vec<ProviderInfo> = vec![
            ProviderInfo {
                name: "GLM".to_string(),
                available: available_providers.contains(&LlmProvider::Glm),
            },
            ProviderInfo {
                name: "Anthropic".to_string(),
                available: available_providers.contains(&LlmProvider::Anthropic),
            },
            ProviderInfo {
                name: "OpenAI".to_string(),
                available: available_providers.contains(&LlmProvider::OpenAi),
            },
            ProviderInfo {
                name: "Gemini".to_string(),
                available: available_providers.contains(&LlmProvider::Gemini),
            },
            ProviderInfo {
                name: "Custom".to_string(),
                available: available_providers.contains(&LlmProvider::Custom),
            },
        ];

        let current = LlmClient::from_env().ok().map(|c| c.provider().to_string());

        ProvidersResponse {
            available: providers,
            current,
        }
    })
    .await
    .unwrap_or_else(|_| ProvidersResponse {
        available: vec![],
        current: None,
    });

    Json(result)
}

/// GET /api/llm/execute - LLM 명령어 실행 (SSE 스트리밍)
pub async fn llm_execute_handler(Query(query): Query<ExecuteQuery>) -> Response {
    // SSE 스트림 생성
    let stream = async_stream::stream! {
        let request = ExecuteRequest {
            command: query.command.clone(),
            spec_id: query.spec_id.clone(),
            input: query.input.clone(),
            provider: query.provider.clone(),
            category: None,
        };

        // spawn_blocking으로 blocking LLM 호출 실행
        let events = tokio::task::spawn_blocking(move || {
            let executor = LlmExecutor::default();
            executor.execute_with_events(&request)
        }).await.unwrap_or_else(|e| {
            vec![
                SseEvent::Error(format!("Task failed: {}", e)),
                SseEvent::Done("error".to_string()),
            ]
        });

        for event in events {
            // SseEvent를 Axum SSE Event로 변환
            let sse_event = match &event {
                SseEvent::Status(s) => axum::response::sse::Event::default()
                    .event("status")
                    .data(s.clone()),
                SseEvent::Chunk(s) => axum::response::sse::Event::default()
                    .event("chunk")
                    .data(s.clone()),
                SseEvent::File(f) => axum::response::sse::Event::default()
                    .event("file")
                    .data(serde_json::to_string(f).unwrap_or_default()),
                SseEvent::Error(s) => axum::response::sse::Event::default()
                    .event("error")
                    .data(s.clone()),
                SseEvent::Done(s) => axum::response::sse::Event::default()
                    .event("done")
                    .data(s.clone()),
            };
            yield Ok::<_, Infallible>(sse_event);

            // 이벤트 간 작은 딜레이 (브라우저 버퍼링 방지)
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };

    Sse::new(stream)
        .keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keep-alive"),
        )
        .into_response()
}

/// POST /api/llm/execute - LLM 명령어 실행 (JSON 응답)
#[derive(Deserialize)]
pub struct ExecuteBody {
    pub command: String,
    pub spec_id: String,
    pub input: Option<String>,
    pub provider: Option<String>,
}

#[derive(Serialize)]
pub struct ExecuteResponse {
    pub success: bool,
    pub response: String,
    pub files: Vec<FileEventResponse>,
    pub error: Option<String>,
    pub provider: String,
}

#[derive(Serialize)]
pub struct FileEventResponse {
    pub action: String,
    pub path: String,
    pub content: String,
}

pub async fn llm_execute_json_handler(Json(body): Json<ExecuteBody>) -> impl IntoResponse {
    let request = ExecuteRequest {
        command: body.command,
        spec_id: body.spec_id,
        input: body.input,
        provider: body.provider,
        category: None,
    };

    // spawn_blocking으로 blocking LLM 호출 실행
    let result = tokio::task::spawn_blocking(move || {
        let executor = LlmExecutor::default();
        executor.execute(&request)
    })
    .await;

    match result {
        Ok(result) => {
            let files: Vec<FileEventResponse> = result
                .files
                .into_iter()
                .map(|f| FileEventResponse {
                    action: f.action,
                    path: f.path,
                    content: f.content,
                })
                .collect();

            if result.success {
                (
                    StatusCode::OK,
                    Json(ExecuteResponse {
                        success: true,
                        response: result.response,
                        files,
                        error: None,
                        provider: result.provider,
                    }),
                )
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ExecuteResponse {
                        success: false,
                        response: String::new(),
                        files: vec![],
                        error: result.error,
                        provider: result.provider,
                    }),
                )
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ExecuteResponse {
                success: false,
                response: String::new(),
                files: vec![],
                error: Some(format!("Task execution failed: {}", e)),
                provider: "none".to_string(),
            }),
        ),
    }
}
