//! # OpenAI ChatGPT API Client
//!
//! OpenAI ChatGPT API 클라이언트
//! 인증: OAuth (우선) 또는 OPENAI_API_KEY 환경변수

use serde::{Deserialize, Serialize};
use super::auth::{self, AuthMode};

#[cfg(test)]
use super::auth::OAuthCredential;

const API_URL: &str = "https://api.openai.com/v1/chat/completions";
const DEFAULT_MODEL: &str = "gpt-4o";
const DEFAULT_MAX_TOKENS: u32 = 1024;

/// OpenAI API 클라이언트
pub struct OpenAiClient {
    auth: AuthMode,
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
    NoAuth,
    AuthError(String),
    RequestFailed(String),
    ApiError { status: u16, message: String },
    ParseError(String),
    EmptyResponse,
}

impl std::fmt::Display for OpenAiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenAiError::NoApiKey => write!(f, "OPENAI_API_KEY 환경변수를 설정하세요."),
            OpenAiError::NoAuth => write!(f, "OpenAI 인증 정보가 없습니다. 'gido auth login openai' 또는 OPENAI_API_KEY를 설정하세요."),
            OpenAiError::AuthError(e) => write!(f, "인증 오류: {}", e),
            OpenAiError::RequestFailed(e) => write!(f, "요청 실패: {}", e),
            OpenAiError::ApiError { status, message } => write!(f, "API 오류 ({}): {}", status, message),
            OpenAiError::ParseError(e) => write!(f, "파싱 실패: {}", e),
            OpenAiError::EmptyResponse => write!(f, "빈 응답"),
        }
    }
}

impl std::error::Error for OpenAiError {}

impl OpenAiClient {
    /// API Key로 직접 생성 (하위 호환)
    pub fn new(api_key: String) -> Self {
        Self {
            auth: AuthMode::ApiKey(api_key),
            model: DEFAULT_MODEL.to_string(),
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    /// AuthMode로 생성
    pub fn with_auth(auth: AuthMode) -> Self {
        Self {
            auth,
            model: DEFAULT_MODEL.to_string(),
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    /// 환경에서 자동 생성 (우선순위: OAuth > API Key)
    pub fn from_env() -> Result<Self, OpenAiError> {
        // 1. OAuth 토큰 확인 (자동 refresh 포함)
        if let Some(auth_mode) = auth::resolve_auth_mode("openai") {
            return Ok(Self::with_auth(auth_mode));
        }

        // 2. API Key fallback
        if let Some(api_key) = Self::load_api_key() {
            return Ok(Self::new(api_key));
        }

        Err(OpenAiError::NoAuth)
    }

    /// API Key 환경변수 로드
    pub fn load_api_key() -> Option<String> {
        std::env::var("OPENAI_API_KEY").ok().filter(|k| !k.is_empty())
    }

    /// 사용 가능 여부 (OAuth 토큰 또는 API Key 존재)
    pub fn is_available() -> bool {
        auth::resolve_auth_mode("openai").is_some() || Self::load_api_key().is_some()
    }

    /// Bearer 토큰 문자열
    pub fn bearer_token(&self) -> &str {
        self.auth.token()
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
            .header("Authorization", format!("Bearer {}", self.bearer_token()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_mode_api_key_sends_bearer() {
        let client = OpenAiClient::with_auth(
            AuthMode::ApiKey("sk-test123".to_string())
        );
        assert_eq!(client.bearer_token(), "sk-test123");
    }

    #[test]
    fn test_auth_mode_oauth_sends_bearer() {
        use chrono::{Utc, Duration};
        let cred = OAuthCredential {
            access_token: "oauth_token_xyz".to_string(),
            refresh_token: "rt_123".to_string(),
            expires_at: Utc::now() + Duration::hours(24),
            email: None,
        };
        let client = OpenAiClient::with_auth(
            AuthMode::OAuth(cred)
        );
        assert_eq!(client.bearer_token(), "oauth_token_xyz");
    }

    #[test]
    fn test_new_backward_compat() {
        let client = OpenAiClient::new("sk-old-key".to_string());
        assert_eq!(client.bearer_token(), "sk-old-key");
    }

    #[test]
    fn test_with_model_and_max_tokens() {
        let client = OpenAiClient::new("sk-test".to_string())
            .with_model("gpt-4-turbo")
            .with_max_tokens(2048);
        assert_eq!(client.model, "gpt-4-turbo");
        assert_eq!(client.max_tokens, 2048);
    }

    #[test]
    fn test_no_auth_error_display() {
        let err = OpenAiError::NoAuth;
        let msg = err.to_string();
        assert!(msg.contains("gido auth login openai"));
        assert!(msg.contains("OPENAI_API_KEY"));
    }
}
