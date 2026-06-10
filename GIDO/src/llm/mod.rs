//! # LLM Integration Module
//!
//! 외부 LLM API 통합 모듈
//! 지원 제공자: GLM, Claude, Gemini, ChatGPT, Custom OpenAI

pub mod anthropic;
pub mod auth;
pub mod command_loader;
pub mod compressor;
pub mod context_builder;
pub mod custom;
pub mod executor;
pub mod gemini;
pub mod glm;
pub mod openai;
pub mod router;
pub mod zhipu;

pub use anthropic::AnthropicClient;
pub use command_loader::CommandInfo;
pub use custom::CustomClient;
pub use executor::{ExecuteRequest, LlmExecutor, SseEvent};
pub use gemini::GeminiClient;
pub use glm::GlmClient;
pub use openai::OpenAiClient;
#[allow(deprecated, unused_imports)]
pub use router::{
    estimate_tokens, DelegationCategory, LlmRouter, ModelTier, ReasoningEffort, TaskTier,
};

/// LLM 제공자 종류
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmProvider {
    /// GLM (api.z.ai) - Anthropic 호환
    Glm,
    /// Anthropic Claude 직접 API
    Anthropic,
    /// Google Gemini
    Gemini,
    /// OpenAI ChatGPT
    OpenAi,
    /// Custom OpenAI 호환 API
    Custom,
}

impl std::fmt::Display for LlmProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmProvider::Glm => write!(f, "GLM"),
            LlmProvider::Anthropic => write!(f, "Anthropic"),
            LlmProvider::Gemini => write!(f, "Gemini"),
            LlmProvider::OpenAi => write!(f, "OpenAI"),
            LlmProvider::Custom => write!(f, "Custom"),
        }
    }
}

/// LLM 에러
#[derive(Debug)]
pub enum LlmError {
    /// API 키가 설정되지 않음
    NoApiKey(LlmProvider),
    /// HTTP 요청 실패
    RequestFailed(String),
    /// API 응답 오류
    ApiError { status: u16, message: String },
    /// 응답 파싱 실패
    ParseError(String),
    /// 빈 응답
    EmptyResponse,
    /// 제공자 없음
    NoProvider,
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmError::NoApiKey(provider) => {
                let env_var = match provider {
                    LlmProvider::Glm => "GLM_API_KEY",
                    LlmProvider::Anthropic => "ANTHROPIC_API_KEY",
                    LlmProvider::Gemini => "GEMINI_API_KEY",
                    LlmProvider::OpenAi => "OPENAI_API_KEY 또는 'gido auth login openai'",
                    LlmProvider::Custom => "CUSTOM_LLM_API_KEY",
                };
                write!(
                    f,
                    "{} API 키가 설정되지 않았습니다. {} 환경변수를 설정하세요.",
                    provider, env_var
                )
            }
            LlmError::RequestFailed(e) => write!(f, "API 요청 실패: {}", e),
            LlmError::ApiError { status, message } => {
                write!(f, "API 오류 ({}): {}", status, message)
            }
            LlmError::ParseError(e) => write!(f, "응답 파싱 실패: {}", e),
            LlmError::EmptyResponse => write!(f, "API 응답이 비어있습니다."),
            LlmError::NoProvider => write!(
                f,
                "사용 가능한 LLM 제공자가 없습니다. 환경변수를 설정하세요."
            ),
        }
    }
}

impl std::error::Error for LlmError {}

/// 통합 LLM 클라이언트
/// 사용 가능한 제공자를 자동으로 선택
pub struct LlmClient {
    provider: LlmProvider,
    glm: Option<GlmClient>,
    anthropic: Option<AnthropicClient>,
    gemini: Option<GeminiClient>,
    openai: Option<OpenAiClient>,
    custom: Option<CustomClient>,
}

impl LlmClient {
    fn missing_client_error(provider: LlmProvider) -> LlmError {
        LlmError::RequestFailed(format!("{provider} client is not initialized"))
    }

    /// 환경변수에서 사용 가능한 제공자를 자동 선택하여 생성
    /// 우선순위: GLM > Anthropic > OpenAI > Gemini > Custom
    pub fn from_env() -> Result<Self, LlmError> {
        // GLM 우선
        if GlmClient::is_available() {
            return Ok(Self {
                provider: LlmProvider::Glm,
                glm: Some(GlmClient::from_env().map_err(|_| LlmError::NoApiKey(LlmProvider::Glm))?),
                anthropic: None,
                gemini: None,
                openai: None,
                custom: None,
            });
        }

        // Anthropic
        if AnthropicClient::is_available() {
            return Ok(Self {
                provider: LlmProvider::Anthropic,
                glm: None,
                anthropic: Some(
                    AnthropicClient::from_env()
                        .map_err(|_| LlmError::NoApiKey(LlmProvider::Anthropic))?,
                ),
                gemini: None,
                openai: None,
                custom: None,
            });
        }

        // OpenAI
        if OpenAiClient::is_available() {
            return Ok(Self {
                provider: LlmProvider::OpenAi,
                glm: None,
                anthropic: None,
                gemini: None,
                openai: Some(OpenAiClient::from_env().map_err(|e| match e {
                    openai::OpenAiError::NoAuth => LlmError::NoApiKey(LlmProvider::OpenAi),
                    other => LlmError::RequestFailed(other.to_string()),
                })?),
                custom: None,
            });
        }

        // Gemini
        if GeminiClient::is_available() {
            return Ok(Self {
                provider: LlmProvider::Gemini,
                glm: None,
                anthropic: None,
                gemini: Some(
                    GeminiClient::from_env()
                        .map_err(|_| LlmError::NoApiKey(LlmProvider::Gemini))?,
                ),
                openai: None,
                custom: None,
            });
        }

        // Custom
        if CustomClient::is_available() {
            return Ok(Self {
                provider: LlmProvider::Custom,
                glm: None,
                anthropic: None,
                gemini: None,
                openai: None,
                custom: Some(
                    CustomClient::from_env()
                        .map_err(|_| LlmError::NoApiKey(LlmProvider::Custom))?,
                ),
            });
        }

        Err(LlmError::NoProvider)
    }

    /// 특정 제공자로 생성
    pub fn with_provider(provider: LlmProvider) -> Result<Self, LlmError> {
        match provider {
            LlmProvider::Glm => Ok(Self {
                provider,
                glm: Some(GlmClient::from_env().map_err(|_| LlmError::NoApiKey(provider))?),
                anthropic: None,
                gemini: None,
                openai: None,
                custom: None,
            }),
            LlmProvider::Anthropic => Ok(Self {
                provider,
                glm: None,
                anthropic: Some(
                    AnthropicClient::from_env().map_err(|_| LlmError::NoApiKey(provider))?,
                ),
                gemini: None,
                openai: None,
                custom: None,
            }),
            LlmProvider::Gemini => Ok(Self {
                provider,
                glm: None,
                anthropic: None,
                gemini: Some(GeminiClient::from_env().map_err(|_| LlmError::NoApiKey(provider))?),
                openai: None,
                custom: None,
            }),
            LlmProvider::OpenAi => Ok(Self {
                provider,
                glm: None,
                anthropic: None,
                gemini: None,
                openai: Some(OpenAiClient::from_env().map_err(|e| match e {
                    openai::OpenAiError::NoAuth => LlmError::NoApiKey(provider),
                    other => LlmError::RequestFailed(other.to_string()),
                })?),
                custom: None,
            }),
            LlmProvider::Custom => Ok(Self {
                provider,
                glm: None,
                anthropic: None,
                gemini: None,
                openai: None,
                custom: Some(CustomClient::from_env().map_err(|_| LlmError::NoApiKey(provider))?),
            }),
        }
    }

    /// 현재 제공자 반환
    pub fn provider(&self) -> LlmProvider {
        self.provider
    }

    /// 사용 가능한 제공자 목록 반환
    pub fn available_providers() -> Vec<LlmProvider> {
        let mut providers = Vec::new();
        if GlmClient::is_available() {
            providers.push(LlmProvider::Glm);
        }
        if AnthropicClient::is_available() {
            providers.push(LlmProvider::Anthropic);
        }
        if OpenAiClient::is_available() {
            providers.push(LlmProvider::OpenAi);
        }
        if GeminiClient::is_available() {
            providers.push(LlmProvider::Gemini);
        }
        if CustomClient::is_available() {
            providers.push(LlmProvider::Custom);
        }
        providers
    }

    /// 메시지 전송
    pub fn send_message(&self, prompt: &str) -> Result<String, LlmError> {
        match self.provider {
            LlmProvider::Glm => self
                .glm
                .as_ref()
                .ok_or_else(|| Self::missing_client_error(LlmProvider::Glm))?
                .send_message(prompt)
                .map_err(|e| LlmError::RequestFailed(e.to_string())),
            LlmProvider::Anthropic => self
                .anthropic
                .as_ref()
                .ok_or_else(|| Self::missing_client_error(LlmProvider::Anthropic))?
                .send_message(prompt)
                .map_err(|e| LlmError::RequestFailed(e.to_string())),
            LlmProvider::Gemini => self
                .gemini
                .as_ref()
                .ok_or_else(|| Self::missing_client_error(LlmProvider::Gemini))?
                .send_message(prompt)
                .map_err(|e| LlmError::RequestFailed(e.to_string())),
            LlmProvider::OpenAi => self
                .openai
                .as_ref()
                .ok_or_else(|| Self::missing_client_error(LlmProvider::OpenAi))?
                .send_message(prompt)
                .map_err(|e| LlmError::RequestFailed(e.to_string())),
            LlmProvider::Custom => self
                .custom
                .as_ref()
                .ok_or_else(|| Self::missing_client_error(LlmProvider::Custom))?
                .send_message(prompt)
                .map_err(|e| LlmError::RequestFailed(e.to_string())),
        }
    }

    /// EARS 형식으로 요구사항 변환
    pub fn convert_to_ears(&self, requirement: &str) -> Result<String, LlmError> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client_with_missing_provider(provider: LlmProvider) -> LlmClient {
        LlmClient {
            provider,
            glm: None,
            anthropic: None,
            gemini: None,
            openai: None,
            custom: None,
        }
    }

    #[test]
    fn send_message_returns_error_when_provider_client_missing() {
        for provider in [
            LlmProvider::Glm,
            LlmProvider::Anthropic,
            LlmProvider::Gemini,
            LlmProvider::OpenAi,
            LlmProvider::Custom,
        ] {
            match client_with_missing_provider(provider).send_message("hello") {
                Err(LlmError::RequestFailed(message)) => {
                    assert!(message.contains(&provider.to_string()));
                }
                result => panic!("expected missing client error, got {result:?}"),
            }
        }
    }
}
