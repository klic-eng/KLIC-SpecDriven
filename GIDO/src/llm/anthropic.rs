//! # Anthropic Claude API Client
//!
//! Anthropic Claude 직접 API 클라이언트
//! 환경변수: ANTHROPIC_API_KEY (또는 ANTHROPIC_AUTH_TOKEN)
//!           ANTHROPIC_BASE_URL (선택 — 프록시 엔드포인트)

use serde::{Deserialize, Serialize};

const DEFAULT_API_URL: &str = "https://api.anthropic.com/v1/messages";

fn api_url() -> String {
    std::env::var("ANTHROPIC_BASE_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|base| format!("{}/v1/messages", base.trim_end_matches('/')))
        .unwrap_or_else(|| DEFAULT_API_URL.to_string())
}
const DEFAULT_MODEL: &str = "claude-sonnet-4-20250514";
const DEFAULT_MAX_TOKENS: u32 = 1024;

/// Anthropic API 클라이언트
pub struct AnthropicClient {
    api_key: String,
    model: String,
    max_tokens: u32,
}

#[derive(Debug, Serialize)]
struct Request {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
}

#[derive(Debug, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct Response {
    content: Vec<Content>,
}

#[derive(Debug, Deserialize)]
struct Content {
    #[serde(rename = "type")]
    content_type: String,
    // text is absent for thinking blocks — use Option
    text: Option<String>,
}

#[derive(Debug)]
pub enum AnthropicError {
    NoApiKey,
    RequestFailed(String),
    ApiError { status: u16, message: String },
    ParseError(String),
    EmptyResponse,
}

impl std::fmt::Display for AnthropicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnthropicError::NoApiKey => write!(f, "ANTHROPIC_API_KEY 환경변수를 설정하세요."),
            AnthropicError::RequestFailed(e) => write!(f, "요청 실패: {}", e),
            AnthropicError::ApiError { status, message } => {
                write!(f, "API 오류 ({}): {}", status, message)
            }
            AnthropicError::ParseError(e) => write!(f, "파싱 실패: {}", e),
            AnthropicError::EmptyResponse => write!(f, "빈 응답"),
        }
    }
}

impl std::error::Error for AnthropicError {}

impl AnthropicClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            model: DEFAULT_MODEL.to_string(),
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    pub fn from_env() -> Result<Self, AnthropicError> {
        let api_key = Self::load_api_key().ok_or(AnthropicError::NoApiKey)?;
        let mut client = Self::new(api_key);
        // Use ANTHROPIC_DEFAULT_SONNET_MODEL if set (e.g. proxy model name)
        if let Ok(model) = std::env::var("ANTHROPIC_DEFAULT_SONNET_MODEL") {
            if !model.is_empty() {
                client.model = model;
            }
        }
        Ok(client)
    }

    pub fn load_api_key() -> Option<String> {
        // ANTHROPIC_API_KEY takes precedence; fall back to ANTHROPIC_AUTH_TOKEN (proxy setups)
        std::env::var("ANTHROPIC_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())
            .or_else(|| {
                std::env::var("ANTHROPIC_AUTH_TOKEN")
                    .ok()
                    .filter(|k| !k.is_empty())
            })
    }

    pub fn is_available() -> bool {
        Self::load_api_key().is_some()
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    pub fn send_message(&self, prompt: &str) -> Result<String, AnthropicError> {
        let request = Request {
            model: self.model.clone(),
            max_tokens: self.max_tokens,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
        };

        let timeout_ms = std::env::var("API_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(120_000);
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_millis(timeout_ms))
            .build()
            .unwrap_or_default();
        let response = client
            .post(api_url())
            .header("Content-Type", "application/json")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&request)
            .send()
            .map_err(|e| AnthropicError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(AnthropicError::ApiError {
                status,
                message: body,
            });
        }

        let resp: Response = response
            .json()
            .map_err(|e| AnthropicError::ParseError(e.to_string()))?;

        // Skip thinking blocks — find first content block with type "text"
        resp.content
            .into_iter()
            .find(|c| c.content_type == "text")
            .and_then(|c| c.text)
            .map(|t| t.trim().to_string())
            .ok_or(AnthropicError::EmptyResponse)
    }
}
