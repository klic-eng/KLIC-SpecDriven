//! # OAuth 2.0 PKCE Flow
//!
//! Browser-based OAuth with PKCE (RFC 7636)
//! Local HTTP callback server on 127.0.0.1:9119
//! 포트 9119는 OpenAI redirect_uri 등록에 고정되어야 함

use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngCore;

use super::{OPENAI_CLIENT_ID as CLIENT_ID, OPENAI_AUTH_URL as AUTH_URL, OPENAI_TOKEN_URL as TOKEN_URL};

const REDIRECT_URI: &str = "http://localhost:1455/auth/callback";
const CALLBACK_PORT: u16 = 1455;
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

/// HTTP 클라이언트 생성 (Cloudflare 통과용 브라우저 헤더)
fn build_http_client() -> reqwest::blocking::Client {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::USER_AGENT,
        reqwest::header::HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"),
    );
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static("application/json, text/plain, */*"),
    );
    headers.insert(
        reqwest::header::ACCEPT_LANGUAGE,
        reqwest::header::HeaderValue::from_static("en-US,en;q=0.9"),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-ch-ua"),
        reqwest::header::HeaderValue::from_static(r#""Not_A Brand";v="8", "Chromium";v="120", "Google Chrome";v="120""#),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-ch-ua-mobile"),
        reqwest::header::HeaderValue::from_static("?0"),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-ch-ua-platform"),
        reqwest::header::HeaderValue::from_static("Windows"),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-fetch-dest"),
        reqwest::header::HeaderValue::from_static("empty"),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-fetch-mode"),
        reqwest::header::HeaderValue::from_static("cors"),
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("sec-fetch-site"),
        reqwest::header::HeaderValue::from_static("same-site"),
    );

    reqwest::blocking::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}

/// 인증 URL 생성 (모든 파라미터 URL 인코딩)
pub fn build_auth_url(challenge: &str, state: &str) -> String {
    let encoded_redirect = urlencoding::encode(REDIRECT_URI);
    let encoded_scope = urlencoding::encode(SCOPE);
    let encoded_challenge = urlencoding::encode(challenge);
    let encoded_state = urlencoding::encode(state);
    format!(
        "{}?client_id={}&response_type=code&code_challenge_method=S256\
         &code_challenge={}&redirect_uri={}&state={}&scope={}\
         &originator=codex_cli_rs&codex_cli_simplified_flow=true\
         &id_token_add_organizations=true",
        AUTH_URL, CLIENT_ID, encoded_challenge, encoded_redirect, encoded_state, encoded_scope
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
    let client = build_http_client();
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
    let client = build_http_client();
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

/// HTML 특수문자 이스케이프 (XSS 방지)
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
     .replace('<', "&lt;")
     .replace('>', "&gt;")
     .replace('"', "&quot;")
     .replace('\'', "&#39;")
}

/// HTTP 성공 응답 전송
fn send_success_html(stream: &mut std::net::TcpStream) {
    use std::io::Write;
    let html = "<html><body><h1>GIDO 인증 완료!</h1><p>이 창을 닫아도 됩니다.</p></body></html>";
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
        html.len(), html
    );
    stream.write_all(response.as_bytes()).ok();
}

/// HTTP 에러 응답 전송 (HTML 이스케이프 적용)
fn send_error_html(stream: &mut std::net::TcpStream, error: &str, desc: &str) {
    use std::io::Write;
    let html = format!(
        "<html><body><h1>인증 실패</h1><p>{}: {}</p></body></html>",
        html_escape(error), html_escape(desc)
    );
    let response = format!(
        "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
        html.len(), html
    );
    stream.write_all(response.as_bytes()).ok();
}

/// 쿼리스트링 파싱
fn parse_query_params(query: &str) -> std::collections::HashMap<String, String> {
    query.split('&')
        .filter_map(|p| {
            let mut kv = p.split('=');
            let key = kv.next()?;
            let value = kv.next()?;
            // URL 디코딩 적용
            let decoded = urlencoding::decode(value)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(value));
            Some((key.to_string(), decoded.to_string()))
        })
        .collect()
}

/// 로컬 HTTP 서버로 OAuth 콜백 대기
fn wait_for_callback(expected_state: &str) -> Result<String, PkceError> {
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind(format!("127.0.0.1:{}", CALLBACK_PORT))
        .map_err(|e| PkceError::ServerError(format!("포트 {} 바인딩 실패: {}", CALLBACK_PORT, e)))?;

    listener
        .set_nonblocking(true)
        .map_err(|e| PkceError::ServerError(e.to_string()))?;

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

                if let Some(result) = handle_callback_request(&request, expected_state, &mut stream) {
                    return result;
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

/// 콜백 HTTP 요청 처리
fn handle_callback_request(
    request: &str,
    expected_state: &str,
    stream: &mut std::net::TcpStream,
) -> Option<Result<String, PkceError>> {
    // GET /auth/callback?code=xxx&state=yyy 파싱
    let path = request.split(' ').nth(1)?;
    let qs = path.split('?').nth(1)?;
    let params = parse_query_params(qs);

    if let (Some(code), Some(state)) = (params.get("code"), params.get("state")) {
        if state == expected_state {
            send_success_html(stream);
            return Some(Ok(code.clone()));
        }
    }

    if let Some(error) = params.get("error") {
        let desc = params.get("error_description").map(|s| s.as_str()).unwrap_or("");
        send_error_html(stream, error, desc);
        return Some(Err(PkceError::InvalidGrant(format!("{}: {}", error, desc))));
    }

    None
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
        assert!(url.contains("offline_access"));
        assert!(url.contains("originator=codex_cli_rs"));
        assert!(url.contains("id_token_add_organizations=true"));
    }

    #[test]
    fn test_build_auth_url_uses_encoded_redirect_uri() {
        let url = build_auth_url("c", "s");
        assert!(url.contains("redirect_uri=http%3A%2F%2Flocalhost%3A1455%2Fauth%2Fcallback"));
        assert!(!url.contains("redirect_uri=http://localhost:1455/"));
    }

    #[test]
    fn test_html_escape_prevents_xss() {
        let escaped = html_escape("<script>alert('xss')</script>");
        assert!(!escaped.contains('<'));
        assert!(!escaped.contains('>'));
        assert!(escaped.contains("&lt;script&gt;"));
    }

    #[test]
    fn test_parse_query_params_decodes_values() {
        let params = parse_query_params("code=abc%20def&state=xyz");
        assert_eq!(params.get("code").unwrap(), "abc def");
        assert_eq!(params.get("state").unwrap(), "xyz");
    }
}
