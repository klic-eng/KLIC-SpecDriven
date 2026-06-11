//! # GLM API Client
//!
//! GLM (api.z.ai) API 클라이언트
//! Anthropic API 호환 형식 사용

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// GLM API 기본 설정
const DEFAULT_API_URL: &str = "https://api.z.ai/api/anthropic/v1/messages";
const DEFAULT_MODEL: &str = "claude-sonnet-4-20250514";
const DEFAULT_MAX_TOKENS: u32 = 4096;

/// autofix.toml 설정 구조체
#[derive(Debug, Deserialize, Default)]
struct AutofixConfig {
    llm: Option<LlmConfig>,
}

#[derive(Debug, Deserialize, Default)]
struct LlmConfig {
    api_key: Option<String>,
    api_endpoint: Option<String>,
    model: Option<String>,
    #[serde(default)]
    _timeout_seconds: Option<u64>,
    #[serde(default)]
    _max_retries: Option<u32>,
    max_tokens: Option<u32>,
}

/// GLM API 클라이언트
pub struct GlmClient {
    api_key: String,
    api_url: String,
    model: String,
    max_tokens: u32,
}

/// GLM API 요청 구조체
#[derive(Debug, Serialize)]
struct GlmRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<GlmMessage>,
}

/// GLM API 메시지
#[derive(Debug, Serialize)]
struct GlmMessage {
    role: String,
    content: String,
}

/// GLM API 응답
#[derive(Debug, Deserialize)]
struct GlmResponse {
    content: Vec<GlmContent>,
}

/// GLM API 응답 내용
#[derive(Debug, Deserialize)]
struct GlmContent {
    text: String,
}

/// GLM API 에러
#[derive(Debug)]
pub enum GlmError {
    /// API 키가 설정되지 않음
    NoApiKey,
    /// HTTP 요청 실패
    RequestFailed(String),
    /// API 응답 오류
    ApiError { status: u16, message: String },
    /// 응답 파싱 실패
    ParseError(String),
    /// 빈 응답
    EmptyResponse,
}

impl std::fmt::Display for GlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GlmError::NoApiKey => write!(f, "GLM API 키가 설정되지 않았습니다. GLM_API_KEY 환경변수 또는 .gido/config/autofix.toml을 설정하세요."),
            GlmError::RequestFailed(e) => write!(f, "GLM API 요청 실패: {}", e),
            GlmError::ApiError { status, message } => write!(f, "GLM API 오류 ({}): {}", status, message),
            GlmError::ParseError(e) => write!(f, "GLM API 응답 파싱 실패: {}", e),
            GlmError::EmptyResponse => write!(f, "GLM API 응답이 비어있습니다."),
        }
    }
}

impl std::error::Error for GlmError {}

impl GlmClient {
    /// API 키로 클라이언트 생성
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            api_url: DEFAULT_API_URL.to_string(),
            model: DEFAULT_MODEL.to_string(),
            max_tokens: DEFAULT_MAX_TOKENS,
        }
    }

    /// 환경변수/설정파일에서 API 키를 로드하여 클라이언트 생성
    pub fn from_env() -> Result<Self, GlmError> {
        let config = Self::load_config();
        let api_key = Self::load_api_key().ok_or(GlmError::NoApiKey)?;

        let mut client = Self::new(api_key);

        // autofix.toml에서 추가 설정 적용
        if let Some(llm) = config.llm {
            if let Some(endpoint) = llm.api_endpoint {
                client.api_url = endpoint;
            }
            if let Some(model) = llm.model {
                client.model = model;
            }
            if let Some(max_tokens) = llm.max_tokens {
                client.max_tokens = max_tokens;
            }
        }

        Ok(client)
    }

    /// autofix.toml 설정 파일 로드
    fn load_config() -> AutofixConfig {
        let config_paths = [
            crate::gido_paths::config_dir().join("autofix.toml"),
            dirs::home_dir()
                .map(|h| h.join(".gido/config/autofix.toml"))
                .unwrap_or_default(),
        ];

        Self::load_config_from_paths(&config_paths)
    }

    fn load_config_from_paths(config_paths: &[PathBuf]) -> AutofixConfig {
        for path in config_paths {
            if is_real_file(path) {
                if let Ok(content) = std::fs::read_to_string(path) {
                    if let Ok(config) = toml::from_str::<AutofixConfig>(&content) {
                        return config;
                    }
                }
            }
        }

        AutofixConfig::default()
    }

    /// API 키 로드 (환경변수 우선, 없으면 autofix.toml)
    pub fn load_api_key() -> Option<String> {
        // 1. 환경변수 우선
        if let Ok(key) = std::env::var("GLM_API_KEY") {
            if !key.is_empty() {
                return Some(key);
            }
        }

        // 2. autofix.toml에서 로드
        let config = Self::load_config();
        config.llm.and_then(|l| l.api_key).filter(|k| !k.is_empty())
    }

    /// API 키 설정 여부 확인
    pub fn is_available() -> bool {
        Self::load_api_key().is_some()
    }

    /// API URL 변경
    pub fn with_api_url(mut self, url: &str) -> Self {
        self.api_url = url.to_string();
        self
    }

    /// 모델 변경
    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    /// 최대 토큰 수 변경
    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    /// 메시지 전송 (블로킹)
    pub fn send_message(&self, prompt: &str) -> Result<String, GlmError> {
        let request = GlmRequest {
            model: self.model.clone(),
            max_tokens: self.max_tokens,
            messages: vec![GlmMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
        };

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(&self.api_url)
            .header("Content-Type", "application/json")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&request)
            .send()
            .map_err(|e| GlmError::RequestFailed(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(GlmError::ApiError {
                status,
                message: body,
            });
        }

        let glm_response: GlmResponse = response
            .json()
            .map_err(|e| GlmError::ParseError(e.to_string()))?;

        glm_response
            .content
            .first()
            .map(|c| c.text.trim().to_string())
            .ok_or(GlmError::EmptyResponse)
    }

    /// EARS 형식으로 요구사항 변환
    pub fn convert_to_ears(&self, requirement: &str) -> Result<String, GlmError> {
        let prompt = format!(
            r#"Convert the following requirement to EARS (Easy Approach to Requirements Syntax) format.

EARS Format Rules:
- Use WHEN/IF/WHERE/WHILE for conditions
- Use THE SYSTEM before action verbs
- Use RFC 2119 keywords: MUST, SHALL, SHOULD, MAY (uppercase only)
- Format: [WHEN/IF/WHERE/WHILE <condition>] THE SYSTEM [MUST/SHALL/SHOULD/MAY] <action>

Original requirement:
{}

Provide ONLY the converted requirement in EARS format. No explanations."#,
            requirement
        );

        self.send_message(&prompt)
    }

    /// 스펙 품질 개선 제안
    pub fn suggest_improvements(&self, spec_content: &str) -> Result<String, GlmError> {
        let prompt = format!(
            r#"Analyze the following specification and suggest improvements for EARS format compliance and RFC 2119 keyword usage.

Specification:
{}

Provide a brief list of specific improvements (max 5 items). Focus on:
1. Requirements missing EARS format (WHEN/IF/THE SYSTEM SHALL)
2. Incorrect RFC 2119 keyword usage (lowercase instead of UPPERCASE)
3. Ambiguous language that should use RFC 2119 keywords"#,
            spec_content
        );

        self.send_message(&prompt)
    }
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_key_detection() {
        let _ = GlmClient::load_api_key();
    }

    #[test]
    fn test_is_available() {
        let _ = GlmClient::is_available();
    }

    #[test]
    fn test_load_config() {
        let config = GlmClient::load_config();
        let _ = config;
    }

    #[cfg(unix)]
    #[test]
    fn load_config_from_paths_ignores_symlinked_config() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "[llm]\napi_key = \"leaked\"\n").unwrap();
        let link = dir.path().join("autofix.toml");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        let config = GlmClient::load_config_from_paths(&[link]);

        assert!(config.llm.is_none());
    }
}
