//! # Custom OpenAI-Compatible API Client
//!
//! OpenAI 호환 API 클라이언트 (LM Studio, Ollama, vLLM 등)
//! 환경변수: CUSTOM_LLM_API_KEY, CUSTOM_LLM_BASE_URL, CUSTOM_LLM_MODEL

use serde::{Deserialize, Serialize};

const DEFAULT_BASE_URL: &str = "http://localhost:1234/v1";
const DEFAULT_MODEL: &str = "local-model";
const DEFAULT_MAX_TOKENS: u32 = 1024;

/// Custom OpenAI 호환 API 클라이언트
pub struct CustomClient {
    api_key: String,
    base_url: String,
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
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Debug)]
pub enum CustomError {
    NoApiKey,
    RequestFailed(String),
    ApiError { status: u16, message: String },
    ParseError(String),
    EmptyResponse,
}

impl std::fmt::Display for CustomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CustomError::NoApiKey => write!(f, "CUSTOM_LLM_API_KEY 환경변수를 설정하세요."),
            CustomError::RequestFailed(e) => write!(f, "요청 실패: {}", e),
            CustomError::ApiError { status, message } => write!(f, "API 오류 ({}): {}", status, message),
            CustomError::ParseError(e) => write!(f, "파싱 실패: {}", e),
            CustomError::EmptyResponse => write!(f, "빈 응답"),
        }
    }
}

impl std::error::Error for CustomError {}

impl CustomClient {
    pub fn new(api_key: String, base_url: String, model: String) -> Self {
        Self {
            api_key,
            base_url,
            model,
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    pub fn from_env() -> Result<Self, CustomError> {
        let api_key = Self::load_api_key().ok_or(CustomError::NoApiKey)?;
        let base_url = std::env::var("CUSTOM_LLM_BASE_URL")
            .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());
        let model = std::env::var("CUSTOM_LLM_MODEL")
            .unwrap_or_else(|_| DEFAULT_MODEL.to_string());
        Ok(Self::new(api_key, base_url, model))
    }

    pub fn load_api_key() -> Option<String> {
        std::env::var("CUSTOM_LLM_API_KEY").ok().filter(|k| !k.is_empty())
    }

    pub fn is_available() -> bool {
        Self::load_api_key().is_some()
    }

    pub fn with_base_url(mut self, url: &str) -> Self {
        self.base_url = url.to_string();
        self
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    pub fn send_message(&self, prompt: &str) -> Result<String, CustomError> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));

        let request = Request {
            model: self.model.clone(),
            max_tokens: self.max_tokens,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
        };

        let client = reqwest::blocking::Client::new();
        let mut req = client
            .post(&url)
            .header("Content-Type", "application/json");

        // API 키가 있으면 Authorization 헤더 추가
        if !self.api_key.is_empty() && self.api_key != "none" {
            req = req.header("Authorization", format!("Bearer {}", self.api_key));
        }

        let response = req
            .json(&request)
            .send()
            .map_err(|e| CustomError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(CustomError::ApiError { status, message: body });
        }

        let resp: Response = response
            .json()
            .map_err(|e| CustomError::ParseError(e.to_string()))?;

        resp.choices
            .first()
            .map(|c| c.message.content.trim().to_string())
            .ok_or(CustomError::EmptyResponse)
    }
}
