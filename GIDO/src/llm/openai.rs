//! # OpenAI ChatGPT API Client
//!
//! OpenAI ChatGPT API 클라이언트
//! 환경변수: OPENAI_API_KEY

use serde::{Deserialize, Serialize};

const API_URL: &str = "https://api.openai.com/v1/chat/completions";
const DEFAULT_MODEL: &str = "gpt-4o";
const DEFAULT_MAX_TOKENS: u32 = 1024;

/// OpenAI API 클라이언트
pub struct OpenAiClient {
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
pub enum OpenAiError {
    NoApiKey,
    RequestFailed(String),
    ApiError { status: u16, message: String },
    ParseError(String),
    EmptyResponse,
}

impl std::fmt::Display for OpenAiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenAiError::NoApiKey => write!(f, "OPENAI_API_KEY 환경변수를 설정하세요."),
            OpenAiError::RequestFailed(e) => write!(f, "요청 실패: {}", e),
            OpenAiError::ApiError { status, message } => write!(f, "API 오류 ({}): {}", status, message),
            OpenAiError::ParseError(e) => write!(f, "파싱 실패: {}", e),
            OpenAiError::EmptyResponse => write!(f, "빈 응답"),
        }
    }
}

impl std::error::Error for OpenAiError {}

impl OpenAiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            model: DEFAULT_MODEL.to_string(),
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    pub fn from_env() -> Result<Self, OpenAiError> {
        let api_key = Self::load_api_key().ok_or(OpenAiError::NoApiKey)?;
        Ok(Self::new(api_key))
    }

    pub fn load_api_key() -> Option<String> {
        std::env::var("OPENAI_API_KEY").ok().filter(|k| !k.is_empty())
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

    pub fn send_message(&self, prompt: &str) -> Result<String, OpenAiError> {
        let request = Request {
            model: self.model.clone(),
            max_tokens: self.max_tokens,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
        };

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(API_URL)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .map_err(|e| OpenAiError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(OpenAiError::ApiError { status, message: body });
        }

        let resp: Response = response
            .json()
            .map_err(|e| OpenAiError::ParseError(e.to_string()))?;

        resp.choices
            .first()
            .map(|c| c.message.content.trim().to_string())
            .ok_or(OpenAiError::EmptyResponse)
    }
}
