//! # OAuth Authentication Module
//!
//! Provider-agnostic OAuth 인증 관리
//! - PKCE flow (브라우저 기반)
//! - Device Code flow (헤드리스 환경)
//! - Token 저장/갱신 (.gido/auth.json)

pub mod device_code;
pub mod pkce;
pub mod token;

pub use device_code::DeviceCodeError;
pub use pkce::PkceError;
pub use token::{AuthMode, OAuthCredential, TokenError, TokenStore};

/// OpenAI OAuth Public Client ID (OpenAI Codex)
/// NOTE: 이 client_id는 OpenAI Codex CLI의 공개 클라이언트 ID입니다.
/// 구현 전 OpenAI 공식 문서/소스에서 유효성을 반드시 확인하세요.
pub const OPENAI_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
pub const OPENAI_AUTH_URL: &str = "https://auth.openai.com/oauth/authorize";
pub const OPENAI_TOKEN_URL: &str = "https://auth.openai.com/oauth/token";

use chrono::{Duration, Utc};
use std::io::ErrorKind;
use std::path::Path;

/// 통합 인증 에러
#[derive(Debug)]
pub enum AuthError {
    Pkce(PkceError),
    DeviceCode(DeviceCodeError),
    Token(TokenError),
    RefreshFailed(String),
    UnsupportedProvider(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::Pkce(e) => write!(f, "PKCE 인증 오류: {}", e),
            AuthError::DeviceCode(e) => write!(f, "Device Code 인증 오류: {}", e),
            AuthError::Token(e) => write!(f, "토큰 오류: {}", e),
            AuthError::RefreshFailed(e) => write!(
                f,
                "토큰 갱신 실패: {}. 'gido auth login openai'로 다시 로그인하세요.",
                e
            ),
            AuthError::UnsupportedProvider(p) => write!(f, "지원하지 않는 제공자: {}", p),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<PkceError> for AuthError {
    fn from(e: PkceError) -> Self {
        AuthError::Pkce(e)
    }
}

impl From<DeviceCodeError> for AuthError {
    fn from(e: DeviceCodeError) -> Self {
        AuthError::DeviceCode(e)
    }
}

impl From<TokenError> for AuthError {
    fn from(e: TokenError) -> Self {
        AuthError::Token(e)
    }
}

/// OAuth 로그인 수행 + 토큰 저장
pub fn login(provider: &str, use_device_code: bool) -> Result<(), AuthError> {
    match provider {
        "openai" => {
            let token_resp = if use_device_code {
                device_code::run_device_code_flow()?
            } else {
                pkce::run_pkce_flow()?
            };

            let credential = OAuthCredential {
                access_token: token_resp.access_token,
                refresh_token: token_resp.refresh_token.unwrap_or_default(),
                expires_at: Utc::now()
                    + Duration::seconds(token_resp.expires_in.unwrap_or(86400) as i64),
                email: None,
            };

            let store = TokenStore::from_gido_dir().ok_or_else(|| {
                AuthError::Token(TokenError::StorageError(
                    ".gido 디렉토리를 찾을 수 없습니다".to_string(),
                ))
            })?;

            store.save(provider, &credential)?;

            // .gitignore에 auth.json 추가
            ensure_gitignore_has_auth();

            println!("✅ OpenAI 인증 성공! 토큰이 .gido/auth.json에 저장되었습니다.");
            Ok(())
        }
        _ => Err(AuthError::UnsupportedProvider(provider.to_string())),
    }
}

/// 로그아웃 (토큰 삭제)
pub fn logout(provider: &str) -> Result<(), AuthError> {
    let store = TokenStore::from_gido_dir().ok_or_else(|| {
        AuthError::Token(TokenError::StorageError(
            ".gido 디렉토리를 찾을 수 없습니다".to_string(),
        ))
    })?;

    store.remove(provider)?;
    println!("✅ {} 토큰이 삭제되었습니다.", provider);
    Ok(())
}

/// 인증 상태 표시
pub fn status() -> Result<(), AuthError> {
    let store = match TokenStore::from_gido_dir() {
        Some(s) => s,
        None => {
            println!("ℹ️  .gido 디렉토리가 없습니다. 'gido init'으로 초기화하세요.");
            return Ok(());
        }
    };

    let providers = store.list_providers();
    if providers.is_empty() {
        println!("ℹ️  저장된 인증 정보가 없습니다.");
        println!("   'gido auth login openai'로 로그인하세요.");
        return Ok(());
    }

    println!("📋 인증 상태:");
    for (name, valid) in &providers {
        let status = if *valid { "✅ 유효" } else { "❌ 만료" };
        println!("   {} {}", name, status);
    }

    // API Key 상태도 표시
    if std::env::var("OPENAI_API_KEY")
        .ok()
        .filter(|k| !k.is_empty())
        .is_some()
    {
        println!("   openai (API Key) ✅ 설정됨");
    }

    Ok(())
}

/// 유효한 AuthMode 가져오기 (OAuth > ApiKey 우선순위)
/// 만료된 OAuth 토큰은 자동 refresh 시도
pub fn resolve_auth_mode(provider: &str) -> Option<AuthMode> {
    // 1. OAuth 토큰 확인
    if let Some(store) = TokenStore::from_gido_dir() {
        if let Ok(cred) = store.load(provider) {
            if cred.expires_at > Utc::now() {
                return Some(AuthMode::OAuth(cred));
            }

            // 만료 시 refresh 시도 (immutable - 새 credential 생성)
            if !cred.refresh_token.is_empty() {
                match pkce::refresh_token(&cred.refresh_token) {
                    Ok(refreshed) => {
                        let new_cred = OAuthCredential {
                            access_token: refreshed.access_token,
                            refresh_token: refreshed
                                .refresh_token
                                .unwrap_or_else(|| cred.refresh_token.clone()),
                            expires_at: Utc::now()
                                + Duration::seconds(refreshed.expires_in.unwrap_or(86400) as i64),
                            email: cred.email.clone(),
                        };
                        let _ = store.save(provider, &new_cred);
                        return Some(AuthMode::OAuth(new_cred));
                    }
                    Err(e) => {
                        eprintln!("⚠️  OAuth 토큰 갱신 실패: {}. 'gido auth login {}'로 다시 로그인하세요.", e, provider);
                    }
                }
            }
        }
    }

    None
}

/// .gitignore에 auth.json 추가
fn ensure_gitignore_has_auth() {
    let gido_dir = crate::gido_paths::gido_dir();
    // 프로젝트 루트의 .gitignore 찾기
    if let Some(root) = gido_dir.parent() {
        let _ = ensure_gitignore_has_auth_at(root);
    }
}

fn ensure_gitignore_has_auth_at(root: &Path) -> Result<(), String> {
    ensure_real_root(root)?;

    let gitignore = root.join(".gitignore");
    let content = match gitignore.symlink_metadata() {
        Ok(_) if is_real_file(&gitignore) => {
            std::fs::read_to_string(&gitignore).map_err(|e| format!("Read .gitignore: {}", e))?
        }
        Ok(_) => {
            return Err(format!(
                ".gitignore path is not a real file: {}",
                gitignore.display()
            ));
        }
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("Check .gitignore: {}", e)),
    };

    if content.contains("auth.json") {
        return Ok(());
    }

    let updated = if content.ends_with('\n') || content.is_empty() {
        format!("{}# OAuth tokens (K-SEC-001)\n.gido/auth.json\n", content)
    } else {
        format!("{}\n# OAuth tokens (K-SEC-001)\n.gido/auth.json\n", content)
    };
    std::fs::write(&gitignore, updated).map_err(|e| format!("Write .gitignore: {}", e))?;
    Ok(())
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_real_root(path: &Path) -> Result<(), String> {
    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "project root is not a real directory: {}",
            path.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn ensure_gitignore_has_auth_at_rejects_symlinked_gitignore() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join(".gitignore")).unwrap();

        assert!(ensure_gitignore_has_auth_at(dir.path()).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }
}
