//! # Google Gemini API Client
//!
//! Google Gemini API 클라이언트
//! 환경변수: GEMINI_API_KEY

use serde::{Deserialize, Serialize};

const API_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";
const DEFAULT_MODEL: &str = "gemini-2.0-flash";

/// Gemini API 클라이언트
pub struct GeminiClient {
    api_key: String,
    model: String,
}

#[derive(Debug, Serialize)]
struct Request {
    contents: Vec<ContentRequest>,
}

#[derive(Debug, Serialize)]
struct ContentRequest {
    parts: Vec<Part>,
}

#[derive(Debug, Serialize)]
struct Part {
    text: String,
}

#[derive(Debug, Deserialize)]
struct Response {
    candidates: Vec<Candidate>,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    content: ContentResponse,
}

#[derive(Debug, Deserialize)]
struct ContentResponse {
    parts: Vec<PartResponse>,
}

#[derive(Debug, Deserialize)]
struct PartResponse {
    text: String,
}

#[derive(Debug)]
pub enum GeminiError {
    NoApiKey,
    RequestFailed(String),
    ApiError { status: u16, message: String },
    ParseError(String),
    EmptyResponse,
}

impl std::fmt::Display for GeminiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GeminiError::NoApiKey => write!(f, "GEMINI_API_KEY 환경변수를 설정하세요."),
            GeminiError::RequestFailed(e) => write!(f, "요청 실패: {}", e),
            GeminiError::ApiError { status, message } => write!(f, "API 오류 ({}): {}", status, message),
            GeminiError::ParseError(e) => write!(f, "파싱 실패: {}", e),
            GeminiError::EmptyResponse => write!(f, "빈 응답"),
        }
    }
}

impl std::error::Error for GeminiError {}

impl GeminiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            model: DEFAULT_MODEL.to_string(),
        }
    }

    pub fn from_env() -> Result<Self, GeminiError> {
        let api_key = Self::load_api_key().ok_or(GeminiError::NoApiKey)?;
        Ok(Self::new(api_key))
    }

    pub fn load_api_key() -> Option<String> {
        std::env::var("GEMINI_API_KEY").ok().filter(|k| !k.is_empty())
    }

    pub fn is_available() -> bool {
        Self::load_api_key().is_some()
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub fn send_message(&self, prompt: &str) -> Result<String, GeminiError> {
        let url = format!("{}/{}:generateContent?key={}", API_URL, self.model, self.api_key);

        let request = Request {
            contents: vec![ContentRequest {
                parts: vec![Part {
                    text: prompt.to_string(),
                }],
            }],
        };

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .map_err(|e| GeminiError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(GeminiError::ApiError { status, message: body });
        }

        let resp: Response = response
            .json()
            .map_err(|e| GeminiError::ParseError(e.to_string()))?;

        resp.candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.trim().to_string())
            .ok_or(GeminiError::EmptyResponse)
    }
}
