//! # Auth Command
//!
//! gido auth login/logout/status 핸들러

use clap::Subcommand;

/// 지원되는 OAuth 제공자 목록
const SUPPORTED_PROVIDERS: &[&str] = &["openai"];

/// Auth 서브커맨드
#[derive(Subcommand)]
pub enum AuthAction {
    /// OAuth 로그인
    Login {
        /// 제공자 (openai)
        provider: String,

        /// Device Code 방식 사용 (헤드리스 환경)
        #[arg(long)]
        device: bool,
    },

    /// 로그아웃 (토큰 삭제)
    Logout {
        /// 제공자 (openai)
        provider: String,
    },

    /// 인증 상태 확인
    Status,
}

/// 제공자 이름 유효성 검사
fn validate_provider(provider: &str) -> Result<(), String> {
    if !SUPPORTED_PROVIDERS.contains(&provider) {
        return Err(format!(
            "지원하지 않는 제공자: '{}'. 지원 목록: {:?}",
            provider, SUPPORTED_PROVIDERS
        ));
    }
    Ok(())
}

/// Auth 명령어 실행
pub fn handle_auth(action: AuthAction) -> Result<(), String> {
    match action {
        AuthAction::Login { ref provider, device } => {
            validate_provider(provider)?;
            crate::llm::auth::login(provider, device)
                .map_err(|e| e.to_string())
        }
        AuthAction::Logout { ref provider } => {
            validate_provider(provider)?;
            crate::llm::auth::logout(provider)
                .map_err(|e| e.to_string())
        }
        AuthAction::Status => {
            crate::llm::auth::status()
                .map_err(|e| e.to_string())
        }
    }
}
