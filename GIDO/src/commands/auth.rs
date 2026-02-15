//! # Auth Command
//!
//! gido auth login/logout/status 핸들러

use clap::Subcommand;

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

/// Auth 명령어 실행
pub fn handle_auth(action: AuthAction) -> Result<(), String> {
    match action {
        AuthAction::Login { provider, device } => {
            crate::llm::auth::login(&provider, device)
                .map_err(|e| e.to_string())
        }
        AuthAction::Logout { provider } => {
            crate::llm::auth::logout(&provider)
                .map_err(|e| e.to_string())
        }
        AuthAction::Status => {
            crate::llm::auth::status()
                .map_err(|e| e.to_string())
        }
    }
}
