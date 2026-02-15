//! # OAuth 2.0 PKCE Flow
//!
//! Browser-based OAuth with PKCE (RFC 7636)
//! Local HTTP callback server on 127.0.0.1:9119

use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngCore;

use super::{OPENAI_CLIENT_ID as CLIENT_ID, OPENAI_AUTH_URL as AUTH_URL, OPENAI_TOKEN_URL as TOKEN_URL};

const REDIRECT_URI: &str = "http://127.0.0.1:9119/auth/callback";
const CALLBACK_PORT: u16 = 9119;
const CALLBACK_TIMEOUT_SECS: u64 = 120;

/// PKCE 에러
#[derive(Debug)]
pub enum PkceError {
    BrowserOpenFailed(String),
    CallbackTimeout,
    TokenExchangeFailed(String),
    InvalidGrant(String),
    ServerError(String),
}

impl std::fmt::Display for PkceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PkceError::BrowserOpenFailed(e) => write!(f, "브라우저를 열 수 없습니다: {}", e),
            PkceError::CallbackTimeout => write!(f, "인증 시간 초과 ({}초)", CALLBACK_TIMEOUT_SECS),
            PkceError::TokenExchangeFailed(e) => write!(f, "토큰 교환 실패: {}", e),
            PkceError::InvalidGrant(e) => write!(f, "인증 거부: {}", e),
            PkceError::ServerError(e) => write!(f, "서버 오류: {}", e),
        }
    }
}

impl std::error::Error for PkceError {}

/// PKCE challenge pair
pub struct PkceChallenge {
    pub verifier: String,
    pub challenge: String,
}

/// PKCE verifier + challenge 생성 (RFC 7636)
pub fn generate_pkce() -> PkceChallenge {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    let verifier = URL_SAFE_NO_PAD.encode(bytes);

    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let digest = hasher.finalize();
    let challenge = URL_SAFE_NO_PAD.encode(digest);

    PkceChallenge { verifier, challenge }
}

/// OAuth scope (offline_access 필수 - refresh_token 발급에 필요)
const SCOPE: &str = "openid profile email offline_access";

/// 인증 URL 생성 (redirect_uri는 URL 인코딩)
pub fn build_auth_url(challenge: &str, state: &str) -> String {
    let encoded_redirect = urlencoding::encode(REDIRECT_URI);
    let encoded_scope = urlencoding::encode(SCOPE);
    format!(
        "{}?client_id={}&response_type=code&code_challenge_method=S256\
         &code_challenge={}&redirect_uri={}&state={}&scope={}\
         &originator=gido_cli&codex_cli_simplified_flow=true",
        AUTH_URL, CLIENT_ID, challenge, encoded_redirect, state, encoded_scope
    )
}

/// 토큰 교환 응답
#[derive(Debug, serde::Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    pub token_type: Option<String>,
}

/// Authorization code → token 교환
pub fn exchange_code(code: &str, verifier: &str) -> Result<TokenResponse, PkceError> {
    let client = reqwest::blocking::Client::new();
    let params = [
        ("grant_type", "authorization_code"),
        ("client_id", CLIENT_ID),
        ("code", code),
        ("redirect_uri", REDIRECT_URI),
        ("code_verifier", verifier),
    ];

    let response = client
        .post(TOKEN_URL)
        .form(&params)
        .send()
        .map_err(|e| PkceError::TokenExchangeFailed(e.to_string()))?;

    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return Err(PkceError::InvalidGrant(body));
    }

    response
        .json::<TokenResponse>()
        .map_err(|e| PkceError::TokenExchangeFailed(e.to_string()))
}

/// Refresh token으로 새 access_token 획득
pub fn refresh_token(refresh_tok: &str) -> Result<TokenResponse, PkceError> {
    let client = reqwest::blocking::Client::new();
    let params = [
        ("grant_type", "refresh_token"),
        ("client_id", CLIENT_ID),
        ("refresh_token", refresh_tok),
    ];

    let response = client
        .post(TOKEN_URL)
        .form(&params)
        .send()
        .map_err(|e| PkceError::TokenExchangeFailed(e.to_string()))?;

    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return Err(PkceError::InvalidGrant(body));
    }

    response
        .json::<TokenResponse>()
        .map_err(|e| PkceError::TokenExchangeFailed(e.to_string()))
}

/// PKCE 브라우저 로그인 플로우 실행
/// 1. PKCE 생성 → 2. 브라우저 열기 → 3. 로컬 콜백 대기 → 4. 토큰 교환
pub fn run_pkce_flow() -> Result<TokenResponse, PkceError> {
    let pkce = generate_pkce();
    let state = URL_SAFE_NO_PAD.encode(&rand::random::<[u8; 16]>());
    let auth_url = build_auth_url(&pkce.challenge, &state);

    println!("🔐 브라우저에서 OpenAI 로그인을 진행합니다...");
    println!("   URL: {}", auth_url);

    // 브라우저 열기
    open::that(&auth_url)
        .map_err(|e| PkceError::BrowserOpenFailed(e.to_string()))?;

    // 로컬 콜백 서버에서 authorization code 대기
    let code = wait_for_callback(&state)?;

    // 토큰 교환
    println!("🔄 토큰 교환 중...");
    exchange_code(&code, &pkce.verifier)
}

/// 로컬 HTTP 서버로 OAuth 콜백 대기
fn wait_for_callback(expected_state: &str) -> Result<String, PkceError> {
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind(format!("127.0.0.1:{}", CALLBACK_PORT))
        .map_err(|e| PkceError::ServerError(format!("포트 {} 바인딩 실패: {}", CALLBACK_PORT, e)))?;

    listener
        .set_nonblocking(true)
        .map_err(|e| PkceError::ServerError(e.to_string()))?;

    // 타임아웃 설정
    let timeout = Duration::from_secs(CALLBACK_TIMEOUT_SECS);
    let start = std::time::Instant::now();

    println!("⏳ 브라우저에서 로그인 완료를 기다리는 중... ({}초 제한)", CALLBACK_TIMEOUT_SECS);

    loop {
        if start.elapsed() > timeout {
            return Err(PkceError::CallbackTimeout);
        }

        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut buf = [0u8; 4096];
                stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);

                // GET /auth/callback?code=xxx&state=yyy 파싱
                if let Some(query) = request.split(' ').nth(1) {
                    if let Some(qs) = query.split('?').nth(1) {
                        let params: HashMap<&str, &str> = qs.split('&')
                            .filter_map(|p| {
                                let mut kv = p.split('=');
                                Some((kv.next()?, kv.next()?))
                            })
                            .collect();

                        if let (Some(code), Some(state)) = (params.get("code"), params.get("state")) {
                            if *state == expected_state {
                                // 성공 응답
                                let html = "<html><body><h1>GIDO 인증 완료!</h1><p>이 창을 닫아도 됩니다.</p></body></html>";
                                let response = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                                    html.len(), html
                                );
                                stream.write_all(response.as_bytes()).ok();
                                return Ok(code.to_string());
                            }
                        }

                        // 에러 파라미터 체크
                        if let Some(error) = params.get("error") {
                            let desc = params.get("error_description").unwrap_or(&"");
                            let html = format!("<html><body><h1>인증 실패</h1><p>{}: {}</p></body></html>", error, desc);
                            let response = format!(
                                "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                                html.len(), html
                            );
                            stream.write_all(response.as_bytes()).ok();
                            return Err(PkceError::InvalidGrant(format!("{}: {}", error, desc)));
                        }
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
                continue;
            }
            Err(e) => return Err(PkceError::ServerError(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_pkce_creates_valid_pair() {
        let pkce = generate_pkce();

        // verifier: base64url encoded 32 bytes → 43 chars
        assert!(pkce.verifier.len() >= 40);
        assert!(pkce.verifier.len() <= 128);

        // challenge: SHA-256 of verifier, base64url encoded → 43 chars
        assert!(pkce.challenge.len() >= 40);
        assert!(pkce.challenge.len() <= 64);

        // verify: SHA-256(verifier) == challenge
        let mut hasher = Sha256::new();
        hasher.update(pkce.verifier.as_bytes());
        let digest = hasher.finalize();
        let expected = URL_SAFE_NO_PAD.encode(digest);
        assert_eq!(pkce.challenge, expected);
    }

    #[test]
    fn test_generate_pkce_unique_each_call() {
        let a = generate_pkce();
        let b = generate_pkce();
        assert_ne!(a.verifier, b.verifier);
        assert_ne!(a.challenge, b.challenge);
    }

    #[test]
    fn test_build_auth_url_contains_required_params() {
        let url = build_auth_url("test_challenge", "test_state");

        assert!(url.contains("client_id=app_EMoamEEZ73f0CkXaXp7hrann"));
        assert!(url.contains("response_type=code"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("code_challenge=test_challenge"));
        assert!(url.contains("redirect_uri="));
        assert!(url.contains("state=test_state"));
        assert!(url.starts_with("https://auth.openai.com/oauth/authorize"));
        // scope에 offline_access 필수 (refresh_token 발급용)
        assert!(url.contains("offline_access"));
        assert!(url.contains("originator=gido_cli"));
    }

    #[test]
    fn test_build_auth_url_uses_encoded_redirect_uri() {
        let url = build_auth_url("c", "s");
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A9119%2Fauth%2Fcallback"));
        // URL 인코딩되지 않은 버전은 포함되지 않아야 함
        assert!(!url.contains("redirect_uri=http://127.0.0.1:9119"));
    }
}
