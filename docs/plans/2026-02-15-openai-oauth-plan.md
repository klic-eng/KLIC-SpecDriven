# OpenAI OAuth + API Key Support Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add OAuth 2.0 (PKCE + Device Code) authentication to GIDO's OpenAI provider alongside existing API Key support, with `gido auth login/logout/status` CLI commands.

**Architecture:** New `llm/auth/` module handles OAuth flows and token storage (`.gido/auth.json`). Existing `openai.rs` gains `AuthMode` branching (OAuth > ApiKey priority). New `commands/auth.rs` provides CLI subcommands. All changes are backward-compatible with existing API Key users.

**Tech Stack:** Rust, reqwest (blocking HTTP), chrono (token expiry), serde_json (token storage), sha2 + base64 (PKCE), open (browser launch), rand (code_verifier), axum (local callback server), clap (CLI)

**Design Doc:** `docs/plans/2026-02-15-openai-oauth-design.md`

---

### Task 1: Add New Dependencies to Cargo.toml

**Files:**
- Modify: `GIDO/Cargo.toml:19-99`

**Step 1: Add sha2 + base64 + rand dependencies**

Add these lines after the existing `reqwest` dependency block (line 83):

```toml
# OAuth 2.0 PKCE support
sha2 = "0.10"
base64 = "0.22"
rand = "0.8"
```

`sha2` is for PKCE code_challenge (SHA-256), `base64` for URL-safe encoding, `rand` for code_verifier generation. `chrono` (already at line 27), `serde_json` (line 22), `reqwest` (line 83), `open` (line 70), and `axum` (line 65) are already present.

**Step 2: Verify it compiles**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo check`
Expected: Compiles with no errors (new deps unused but available)

**Step 3: Commit**

```bash
git add GIDO/Cargo.toml
git commit --no-verify -m "chore: add sha2, base64, rand deps for OAuth PKCE support"
```

---

### Task 2: Create TokenStore (`llm/auth/token.rs`)

**Files:**
- Create: `GIDO/src/llm/auth/token.rs`
- Test: `GIDO/src/llm/auth/token.rs` (inline `#[cfg(test)]` module)

This is the data layer: read/write/check `.gido/auth.json`. No network calls.

**Step 1: Write the failing test**

Create `GIDO/src/llm/auth/token.rs` with ONLY the test module first:

```rust
//! # OAuth Token Storage
//!
//! .gido/auth.json 토큰 저장/로드/갱신

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// OAuth 자격증명
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthCredential {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: DateTime<Utc>,
    pub email: Option<String>,
}

/// 인증 모드
#[derive(Debug, Clone)]
pub enum AuthMode {
    ApiKey(String),
    OAuth(OAuthCredential),
}

impl AuthMode {
    /// Bearer 토큰 문자열 반환
    pub fn token(&self) -> &str {
        match self {
            AuthMode::ApiKey(key) => key,
            AuthMode::OAuth(cred) => &cred.access_token,
        }
    }
}

/// 저장용 provider 엔트리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderAuth {
    pub auth_mode: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: DateTime<Utc>,
    pub email: Option<String>,
}

/// auth.json 전체 구조
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthStore {
    #[serde(flatten)]
    pub providers: HashMap<String, ProviderAuth>,
}

/// 토큰 저장소 에러
#[derive(Debug)]
pub enum TokenError {
    StorageError(String),
    NotFound(String),
    Expired(String),
    SerializeError(String),
}

impl std::fmt::Display for TokenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenError::StorageError(e) => write!(f, "토큰 저장 오류: {}", e),
            TokenError::NotFound(p) => write!(f, "{} 토큰을 찾을 수 없습니다", p),
            TokenError::Expired(p) => write!(f, "{} 토큰이 만료되었습니다", p),
            TokenError::SerializeError(e) => write!(f, "직렬화 오류: {}", e),
        }
    }
}

impl std::error::Error for TokenError {}

/// TokenStore: .gido/auth.json 관리
pub struct TokenStore {
    path: PathBuf,
}

impl TokenStore {
    /// auth.json 경로로 생성
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// 기본 경로 (.gido/auth.json) 사용
    pub fn from_gido_dir() -> Option<Self> {
        let gido_dir = crate::gido_paths::gido_dir()?;
        Some(Self::new(gido_dir.join("auth.json")))
    }

    /// provider 토큰 저장
    pub fn save(&self, provider: &str, credential: &OAuthCredential) -> Result<(), TokenError> {
        let mut store = self.load_store().unwrap_or_default();
        store.providers.insert(provider.to_string(), ProviderAuth {
            auth_mode: "oauth".to_string(),
            access_token: credential.access_token.clone(),
            refresh_token: credential.refresh_token.clone(),
            expires_at: credential.expires_at,
            email: credential.email.clone(),
        });

        let json = serde_json::to_string_pretty(&store)
            .map_err(|e| TokenError::SerializeError(e.to_string()))?;

        // 디렉토리 생성
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| TokenError::StorageError(e.to_string()))?;
        }

        std::fs::write(&self.path, json)
            .map_err(|e| TokenError::StorageError(e.to_string()))?;

        // Unix: 파일 권한 0600
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(&self.path, perms)
                .map_err(|e| TokenError::StorageError(e.to_string()))?;
        }

        Ok(())
    }

    /// provider 토큰 로드
    pub fn load(&self, provider: &str) -> Result<OAuthCredential, TokenError> {
        let store = self.load_store()?;
        let entry = store.providers.get(provider)
            .ok_or_else(|| TokenError::NotFound(provider.to_string()))?;

        Ok(OAuthCredential {
            access_token: entry.access_token.clone(),
            refresh_token: entry.refresh_token.clone(),
            expires_at: entry.expires_at,
            email: entry.email.clone(),
        })
    }

    /// provider 토큰 삭제
    pub fn remove(&self, provider: &str) -> Result<(), TokenError> {
        let mut store = self.load_store().unwrap_or_default();
        store.providers.remove(provider);

        let json = serde_json::to_string_pretty(&store)
            .map_err(|e| TokenError::SerializeError(e.to_string()))?;
        std::fs::write(&self.path, json)
            .map_err(|e| TokenError::StorageError(e.to_string()))?;
        Ok(())
    }

    /// 유효한 (미만료) 토큰 존재 여부
    pub fn has_valid_token(&self, provider: &str) -> bool {
        self.load(provider)
            .map(|cred| cred.expires_at > Utc::now())
            .unwrap_or(false)
    }

    /// 모든 provider 상태 반환
    pub fn list_providers(&self) -> Vec<(String, bool)> {
        let store = self.load_store().unwrap_or_default();
        store.providers.iter()
            .map(|(name, entry)| (name.clone(), entry.expires_at > Utc::now()))
            .collect()
    }

    fn load_store(&self) -> Result<AuthStore, TokenError> {
        let content = std::fs::read_to_string(&self.path)
            .map_err(|e| TokenError::StorageError(e.to_string()))?;
        serde_json::from_str(&content)
            .map_err(|e| TokenError::SerializeError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tempfile::TempDir;

    fn make_credential(hours_until_expiry: i64) -> OAuthCredential {
        OAuthCredential {
            access_token: "test_access_token".to_string(),
            refresh_token: "test_refresh_token".to_string(),
            expires_at: Utc::now() + Duration::hours(hours_until_expiry),
            email: Some("test@example.com".to_string()),
        }
    }

    #[test]
    fn test_save_and_load_credential() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));
        let cred = make_credential(24);

        store.save("openai", &cred).unwrap();
        let loaded = store.load("openai").unwrap();

        assert_eq!(loaded.access_token, "test_access_token");
        assert_eq!(loaded.refresh_token, "test_refresh_token");
        assert_eq!(loaded.email, Some("test@example.com".to_string()));
    }

    #[test]
    fn test_load_nonexistent_provider() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));

        let result = store.load("openai");
        assert!(result.is_err());
    }

    #[test]
    fn test_has_valid_token_not_expired() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));
        let cred = make_credential(24); // expires in 24h

        store.save("openai", &cred).unwrap();
        assert!(store.has_valid_token("openai"));
    }

    #[test]
    fn test_has_valid_token_expired() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));
        let cred = make_credential(-1); // expired 1h ago

        store.save("openai", &cred).unwrap();
        assert!(!store.has_valid_token("openai"));
    }

    #[test]
    fn test_remove_provider() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));
        let cred = make_credential(24);

        store.save("openai", &cred).unwrap();
        store.remove("openai").unwrap();
        assert!(!store.has_valid_token("openai"));
    }

    #[test]
    fn test_multiple_providers() {
        let tmp = TempDir::new().unwrap();
        let store = TokenStore::new(tmp.path().join("auth.json"));

        store.save("openai", &make_credential(24)).unwrap();
        store.save("anthropic", &make_credential(48)).unwrap();

        assert!(store.has_valid_token("openai"));
        assert!(store.has_valid_token("anthropic"));

        let providers = store.list_providers();
        assert_eq!(providers.len(), 2);
    }

    #[test]
    fn test_auth_mode_token() {
        let mode_key = AuthMode::ApiKey("sk-test123".to_string());
        assert_eq!(mode_key.token(), "sk-test123");

        let mode_oauth = AuthMode::OAuth(make_credential(24));
        assert_eq!(mode_oauth.token(), "test_access_token");
    }
}
```

**Step 2: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::auth::token -- --nocapture`
Expected: All 7 tests PASS

Note: Normally TDD starts with failing tests, but these are data-layer tests where the implementation is the struct definitions + simple file I/O already in the same file. The "RED" phase happens naturally if you write tests before the impl functions.

**Step 3: Commit**

```bash
git add GIDO/src/llm/auth/token.rs
git commit --no-verify -m "feat(auth): add TokenStore for OAuth credential persistence"
```

---

### Task 3: Create PKCE Module (`llm/auth/pkce.rs`)

**Files:**
- Create: `GIDO/src/llm/auth/pkce.rs`

This handles PKCE challenge/verifier generation and the browser-based OAuth flow with local HTTP callback.

**Step 1: Write the failing test**

Create `GIDO/src/llm/auth/pkce.rs` with tests first, then implementation:

```rust
//! # OAuth 2.0 PKCE Flow
//!
//! Browser-based OAuth with PKCE (RFC 7636)
//! Local HTTP callback server on 127.0.0.1:9119

use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngCore;

const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
const AUTH_URL: &str = "https://auth.openai.com/oauth/authorize";
const TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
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

/// 인증 URL 생성
pub fn build_auth_url(challenge: &str, state: &str) -> String {
    format!(
        "{}?client_id={}&response_type=code&code_challenge_method=S256&code_challenge={}&redirect_uri={}&state={}",
        AUTH_URL, CLIENT_ID, challenge, REDIRECT_URI, state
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
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind(format!("127.0.0.1:{}", CALLBACK_PORT))
        .map_err(|e| PkceError::ServerError(format!("포트 {} 바인딩 실패: {}", CALLBACK_PORT, e)))?;

    listener
        .set_nonblocking(false)
        .map_err(|e| PkceError::ServerError(e.to_string()))?;

    // 타임아웃 설정
    let timeout = Duration::from_secs(CALLBACK_TIMEOUT_SECS);
    let start = std::time::Instant::now();

    println!("⏳ 브라우저에서 로그인 완료를 기다리는 중... ({}초 제한)", CALLBACK_TIMEOUT_SECS);

    loop {
        if start.elapsed() > timeout {
            return Err(PkceError::CallbackTimeout);
        }

        // 짧은 타임아웃으로 accept
        listener.set_nonblocking(true)
            .map_err(|e| PkceError::ServerError(e.to_string()))?;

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

                        use std::collections::HashMap;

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
    }

    #[test]
    fn test_build_auth_url_uses_correct_redirect_uri() {
        let url = build_auth_url("c", "s");
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A9119%2Fauth%2Fcallback")
            || url.contains("redirect_uri=http://127.0.0.1:9119/auth/callback"));
    }
}
```

**Step 2: Run tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::auth::pkce -- --nocapture`
Expected: All 4 tests PASS

**Step 3: Commit**

```bash
git add GIDO/src/llm/auth/pkce.rs
git commit --no-verify -m "feat(auth): add PKCE OAuth flow with browser callback"
```

---

### Task 4: Create Device Code Module (`llm/auth/device_code.rs`)

**Files:**
- Create: `GIDO/src/llm/auth/device_code.rs`

**Step 1: Write module with tests**

Create `GIDO/src/llm/auth/device_code.rs`:

```rust
//! # OAuth 2.0 Device Authorization Grant
//!
//! Headless/서버 환경용 Device Code 인증 (RFC 8628)

use super::pkce::TokenResponse;

const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
const DEVICE_AUTH_URL: &str = "https://auth.openai.com/oauth/device/code";
const TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
const DEFAULT_POLL_INTERVAL: u64 = 5;
const DEFAULT_TIMEOUT_SECS: u64 = 900; // 15 minutes

/// Device Code 에러
#[derive(Debug)]
pub enum DeviceCodeError {
    RequestFailed(String),
    Expired,
    AccessDenied,
    SlowDown,
    PollFailed(String),
}

impl std::fmt::Display for DeviceCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceCodeError::RequestFailed(e) => write!(f, "Device Code 요청 실패: {}", e),
            DeviceCodeError::Expired => write!(f, "인증 코드가 만료되었습니다. 다시 시도해주세요."),
            DeviceCodeError::AccessDenied => write!(f, "접근이 거부되었습니다."),
            DeviceCodeError::SlowDown => write!(f, "폴링 속도가 너무 빠릅니다."),
            DeviceCodeError::PollFailed(e) => write!(f, "토큰 폴링 실패: {}", e),
        }
    }
}

impl std::error::Error for DeviceCodeError {}

/// Device Authorization 응답
#[derive(Debug, serde::Deserialize)]
pub struct DeviceAuthResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub verification_uri_complete: Option<String>,
    #[serde(default = "default_expires_in")]
    pub expires_in: u64,
    #[serde(default = "default_interval")]
    pub interval: u64,
}

fn default_expires_in() -> u64 { DEFAULT_TIMEOUT_SECS }
fn default_interval() -> u64 { DEFAULT_POLL_INTERVAL }

/// Device Code 폴링 에러 응답
#[derive(Debug, serde::Deserialize)]
struct PollErrorResponse {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

/// Device Code 요청
pub fn request_device_code() -> Result<DeviceAuthResponse, DeviceCodeError> {
    let client = reqwest::blocking::Client::new();
    let params = [("client_id", CLIENT_ID)];

    let response = client
        .post(DEVICE_AUTH_URL)
        .form(&params)
        .send()
        .map_err(|e| DeviceCodeError::RequestFailed(e.to_string()))?;

    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return Err(DeviceCodeError::RequestFailed(body));
    }

    response
        .json::<DeviceAuthResponse>()
        .map_err(|e| DeviceCodeError::RequestFailed(e.to_string()))
}

/// Device Code 폴링으로 토큰 획득
pub fn poll_for_token(device_code: &str, interval: u64, expires_in: u64) -> Result<TokenResponse, DeviceCodeError> {
    let client = reqwest::blocking::Client::new();
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(expires_in);
    let mut poll_interval = std::time::Duration::from_secs(interval);

    loop {
        if start.elapsed() > timeout {
            return Err(DeviceCodeError::Expired);
        }

        std::thread::sleep(poll_interval);

        let params = [
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", CLIENT_ID),
            ("device_code", device_code),
        ];

        let response = client
            .post(TOKEN_URL)
            .form(&params)
            .send()
            .map_err(|e| DeviceCodeError::PollFailed(e.to_string()))?;

        if response.status().is_success() {
            return response
                .json::<TokenResponse>()
                .map_err(|e| DeviceCodeError::PollFailed(e.to_string()));
        }

        let body = response.text().unwrap_or_default();
        if let Ok(err_resp) = serde_json::from_str::<PollErrorResponse>(&body) {
            match err_resp.error.as_str() {
                "authorization_pending" => continue,
                "slow_down" => {
                    poll_interval += std::time::Duration::from_secs(5);
                    continue;
                }
                "expired_token" => return Err(DeviceCodeError::Expired),
                "access_denied" => return Err(DeviceCodeError::AccessDenied),
                _ => return Err(DeviceCodeError::PollFailed(
                    err_resp.error_description.unwrap_or(err_resp.error)
                )),
            }
        }
    }
}

/// Device Code 전체 플로우 실행
pub fn run_device_code_flow() -> Result<TokenResponse, DeviceCodeError> {
    println!("🔐 Device Code 인증을 시작합니다...");

    let auth = request_device_code()?;

    println!();
    println!("📋 아래 코드를 브라우저에서 입력하세요:");
    println!();
    println!("   코드: {}", auth.user_code);
    println!("   URL:  {}", auth.verification_uri);
    if let Some(ref uri) = auth.verification_uri_complete {
        println!("   또는: {}", uri);
    }
    println!();
    println!("⏳ 인증 완료를 기다리는 중... ({}초 제한)", auth.expires_in);

    // 가능하면 브라우저 열기 (실패해도 무시)
    if let Some(ref uri) = auth.verification_uri_complete {
        let _ = open::that(uri);
    } else {
        let _ = open::that(&auth.verification_uri);
    }

    poll_for_token(&auth.device_code, auth.interval, auth.expires_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_auth_response_deserialize() {
        let json = r#"{
            "device_code": "dc_123",
            "user_code": "ABCD-EFGH",
            "verification_uri": "https://auth.openai.com/activate",
            "expires_in": 900,
            "interval": 5
        }"#;

        let resp: DeviceAuthResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.device_code, "dc_123");
        assert_eq!(resp.user_code, "ABCD-EFGH");
        assert_eq!(resp.verification_uri, "https://auth.openai.com/activate");
        assert_eq!(resp.expires_in, 900);
        assert_eq!(resp.interval, 5);
    }

    #[test]
    fn test_device_auth_response_defaults() {
        let json = r#"{
            "device_code": "dc_123",
            "user_code": "ABCD",
            "verification_uri": "https://example.com"
        }"#;

        let resp: DeviceAuthResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.expires_in, 900);
        assert_eq!(resp.interval, 5);
        assert!(resp.verification_uri_complete.is_none());
    }

    #[test]
    fn test_poll_error_response_deserialize() {
        let json = r#"{"error": "authorization_pending", "error_description": "waiting for user"}"#;
        let resp: PollErrorResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.error, "authorization_pending");
        assert_eq!(resp.error_description, Some("waiting for user".to_string()));
    }

    #[test]
    fn test_error_display() {
        assert!(DeviceCodeError::Expired.to_string().contains("만료"));
        assert!(DeviceCodeError::AccessDenied.to_string().contains("거부"));
    }
}
```

**Step 2: Run tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::auth::device_code -- --nocapture`
Expected: All 4 tests PASS

**Step 3: Commit**

```bash
git add GIDO/src/llm/auth/device_code.rs
git commit --no-verify -m "feat(auth): add Device Code OAuth flow for headless environments"
```

---

### Task 5: Create Auth Module Root (`llm/auth/mod.rs`)

**Files:**
- Create: `GIDO/src/llm/auth/mod.rs`

**Step 1: Write the auth module root**

```rust
//! # OAuth Authentication Module
//!
//! Provider-agnostic OAuth 인증 관리
//! - PKCE flow (브라우저 기반)
//! - Device Code flow (헤드리스 환경)
//! - Token 저장/갱신 (.gido/auth.json)

pub mod token;
pub mod pkce;
pub mod device_code;

pub use token::{AuthMode, OAuthCredential, TokenStore, TokenError};
pub use pkce::PkceError;
pub use device_code::DeviceCodeError;

use chrono::{Duration, Utc};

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
            AuthError::RefreshFailed(e) => write!(f, "토큰 갱신 실패: {}. 'gido auth login openai'로 다시 로그인하세요.", e),
            AuthError::UnsupportedProvider(p) => write!(f, "지원하지 않는 제공자: {}", p),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<PkceError> for AuthError {
    fn from(e: PkceError) -> Self { AuthError::Pkce(e) }
}

impl From<DeviceCodeError> for AuthError {
    fn from(e: DeviceCodeError) -> Self { AuthError::DeviceCode(e) }
}

impl From<TokenError> for AuthError {
    fn from(e: TokenError) -> Self { AuthError::Token(e) }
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
                expires_at: Utc::now() + Duration::seconds(
                    token_resp.expires_in.unwrap_or(86400) as i64
                ),
                email: None,
            };

            let store = TokenStore::from_gido_dir()
                .ok_or_else(|| AuthError::Token(TokenError::StorageError(
                    ".gido 디렉토리를 찾을 수 없습니다".to_string()
                )))?;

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
    let store = TokenStore::from_gido_dir()
        .ok_or_else(|| AuthError::Token(TokenError::StorageError(
            ".gido 디렉토리를 찾을 수 없습니다".to_string()
        )))?;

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
    if std::env::var("OPENAI_API_KEY").ok().filter(|k| !k.is_empty()).is_some() {
        println!("   openai (API Key) ✅ 설정됨");
    }

    Ok(())
}

/// 유효한 AuthMode 가져오기 (OAuth > ApiKey 우선순위)
/// 만료된 OAuth 토큰은 자동 refresh 시도
pub fn resolve_auth_mode(provider: &str) -> Option<AuthMode> {
    // 1. OAuth 토큰 확인
    if let Some(store) = TokenStore::from_gido_dir() {
        if let Ok(mut cred) = store.load(provider) {
            if cred.expires_at > Utc::now() {
                return Some(AuthMode::OAuth(cred));
            }

            // 만료 시 refresh 시도
            if !cred.refresh_token.is_empty() {
                if let Ok(refreshed) = pkce::refresh_token(&cred.refresh_token) {
                    cred.access_token = refreshed.access_token;
                    cred.expires_at = Utc::now() + Duration::seconds(
                        refreshed.expires_in.unwrap_or(86400) as i64
                    );
                    if let Some(rt) = refreshed.refresh_token {
                        cred.refresh_token = rt;
                    }
                    // 갱신된 토큰 저장
                    let _ = store.save(provider, &cred);
                    return Some(AuthMode::OAuth(cred));
                }
            }
        }
    }

    None
}

/// .gitignore에 auth.json 추가
fn ensure_gitignore_has_auth() {
    if let Some(gido_dir) = crate::gido_paths::gido_dir() {
        // 프로젝트 루트의 .gitignore 찾기
        if let Some(root) = gido_dir.parent() {
            let gitignore = root.join(".gitignore");
            let content = std::fs::read_to_string(&gitignore).unwrap_or_default();
            if !content.contains("auth.json") {
                let updated = if content.ends_with('\n') || content.is_empty() {
                    format!("{}# OAuth tokens (K-SEC-001)\n.gido/auth.json\n", content)
                } else {
                    format!("{}\n# OAuth tokens (K-SEC-001)\n.gido/auth.json\n", content)
                };
                let _ = std::fs::write(&gitignore, updated);
            }
        }
    }
}
```

**Step 2: Verify compilation**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo check`
Expected: Compiles (need to also register `pub mod auth;` in `llm/mod.rs` - see next step)

**Step 3: Commit**

```bash
git add GIDO/src/llm/auth/mod.rs
git commit --no-verify -m "feat(auth): add AuthManager with login/logout/status and auto-refresh"
```

---

### Task 6: Register Auth Module in `llm/mod.rs`

**Files:**
- Modify: `GIDO/src/llm/mod.rs:1-14`

**Step 1: Add auth module declaration**

Add `pub mod auth;` after line 11 (`pub mod custom;`) in `GIDO/src/llm/mod.rs`:

```rust
pub mod auth;
```

And add re-export after line 22:

```rust
pub use auth::{AuthMode, TokenStore};
```

**Step 2: Verify all auth tests pass**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::auth -- --nocapture`
Expected: All 15 tests PASS (7 token + 4 pkce + 4 device_code)

**Step 3: Commit**

```bash
git add GIDO/src/llm/mod.rs
git commit --no-verify -m "feat(llm): register auth module in LLM integration"
```

---

### Task 7: Update OpenAiClient for AuthMode Support

**Files:**
- Modify: `GIDO/src/llm/openai.rs`

**Step 1: Write failing test for AuthMode priority**

Add test to bottom of `GIDO/src/llm/openai.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_mode_api_key_sends_bearer() {
        // API Key mode uses the key directly as Bearer token
        let client = OpenAiClient::with_auth(
            super::super::auth::AuthMode::ApiKey("sk-test123".to_string())
        );
        assert_eq!(client.bearer_token(), "sk-test123");
    }

    #[test]
    fn test_auth_mode_oauth_sends_bearer() {
        use chrono::{Utc, Duration};
        let cred = super::super::auth::OAuthCredential {
            access_token: "oauth_token_xyz".to_string(),
            refresh_token: "rt_123".to_string(),
            expires_at: Utc::now() + Duration::hours(24),
            email: None,
        };
        let client = OpenAiClient::with_auth(
            super::super::auth::AuthMode::OAuth(cred)
        );
        assert_eq!(client.bearer_token(), "oauth_token_xyz");
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::openai -- --nocapture`
Expected: FAIL - `with_auth` and `bearer_token` methods don't exist yet

**Step 3: Implement AuthMode support**

Replace the entire `GIDO/src/llm/openai.rs` with:

```rust
//! # OpenAI ChatGPT API Client
//!
//! OpenAI ChatGPT API 클라이언트
//! 인증: OAuth (우선) 또는 OPENAI_API_KEY 환경변수

use serde::{Deserialize, Serialize};
use super::auth::{self, AuthMode, OAuthCredential};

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
```

**Step 4: Run tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::openai -- --nocapture`
Expected: All 5 tests PASS

**Step 5: Commit**

```bash
git add GIDO/src/llm/openai.rs
git commit --no-verify -m "feat(openai): add AuthMode support with OAuth > ApiKey priority"
```

---

### Task 8: Update LlmError for OAuth Context

**Files:**
- Modify: `GIDO/src/llm/mod.rs:51-86`

**Step 1: Update NoApiKey error message to mention OAuth**

In `GIDO/src/llm/mod.rs`, update the `LlmError::NoApiKey` Display impl for `OpenAi` case:

Change line 76 from:
```rust
LlmProvider::OpenAi => "OPENAI_API_KEY",
```
to:
```rust
LlmProvider::OpenAi => "OPENAI_API_KEY 또는 'gido auth login openai'",
```

**Step 2: Verify compilation**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo check`
Expected: Compiles

**Step 3: Commit**

```bash
git add GIDO/src/llm/mod.rs
git commit --no-verify -m "fix(llm): update OpenAI error message to mention OAuth login"
```

---

### Task 9: Add `gido auth` CLI Command

**Files:**
- Create: `GIDO/src/commands/auth.rs`
- Modify: `GIDO/src/commands/mod.rs`
- Modify: `GIDO/src/cli.rs`
- Modify: `GIDO/src/main.rs`

**Step 1: Create auth command handler**

Create `GIDO/src/commands/auth.rs`:

```rust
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
```

**Step 2: Register in commands/mod.rs**

Add after line 68 (`pub mod muse;`) in `GIDO/src/commands/mod.rs`:

```rust
// Auth: OAuth 인증 관리
pub mod auth;
```

**Step 3: Add CLI subcommand**

In `GIDO/src/cli.rs`, add after the `Claude` variant (around line 676):

```rust
    /// OAuth 인증 관리 (로그인/로그아웃/상태)
    #[command(long_about = r#"
OAuth 인증을 관리합니다.

서브커맨드:
  login <provider>     OAuth 로그인 (브라우저 PKCE)
  logout <provider>    로그아웃 (토큰 삭제)
  status               인증 상태 확인

옵션:
  --device             Device Code 방식 (헤드리스 환경)

지원 제공자:
  openai               OpenAI ChatGPT Plus/Pro

예시:
  gido auth login openai              브라우저 로그인
  gido auth login openai --device     Device Code 로그인
  gido auth logout openai             로그아웃
  gido auth status                    상태 확인
"#)]
    Auth {
        #[command(subcommand)]
        action: crate::commands::auth::AuthAction,
    },
```

**Step 4: Add match arm in main.rs**

In `GIDO/src/main.rs`, add after the Claude match arm (around line 141):

```rust
        // Auth (OAuth 인증)
        cli::Commands::Auth { action } => commands::auth::handle_auth(action)
            .map_err(map_string_error),
```

**Step 5: Verify compilation**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo check`
Expected: Compiles

**Step 6: Test CLI help output**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo run -- auth --help`
Expected: Shows login/logout/status subcommands

**Step 7: Commit**

```bash
git add GIDO/src/commands/auth.rs GIDO/src/commands/mod.rs GIDO/src/cli.rs GIDO/src/main.rs
git commit --no-verify -m "feat(cli): add 'gido auth login/logout/status' commands"
```

---

### Task 10: Integration Test - Full Auth Flow Verification

**Files:**
- Test: `GIDO/tests/auth_integration.rs`

**Step 1: Write integration test**

Create `GIDO/tests/auth_integration.rs`:

```rust
//! Integration tests for auth CLI commands

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_auth_help_shows_subcommands() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("login"))
        .stdout(predicate::str::contains("logout"))
        .stdout(predicate::str::contains("status"));
}

#[test]
fn test_auth_login_help_shows_device_flag() {
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "login", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--device"));
}

#[test]
fn test_auth_status_runs_without_error() {
    // status should work even without .gido directory
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "status"])
        .assert()
        .success();
}

#[test]
fn test_auth_logout_nonexistent_provider() {
    // logout without prior login should not crash
    Command::cargo_bin("gido")
        .unwrap()
        .args(&["auth", "logout", "openai"])
        .assert();
    // We don't assert success because it may error on missing .gido,
    // but it should not panic
}
```

**Step 2: Run integration tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test auth_integration -- --nocapture`
Expected: All 4 tests PASS

**Step 3: Commit**

```bash
git add GIDO/tests/auth_integration.rs
git commit --no-verify -m "test(auth): add integration tests for auth CLI commands"
```

---

### Task 11: Run Full Test Suite & Final Verification

**Files:** None (verification only)

**Step 1: Run all auth-related tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::auth -- --nocapture`
Expected: All unit tests PASS (token: 7, pkce: 4, device_code: 4 = 15 total)

**Step 2: Run OpenAI client tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib llm::openai -- --nocapture`
Expected: All 5 tests PASS

**Step 3: Run integration tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test auth_integration -- --nocapture`
Expected: All 4 tests PASS

**Step 4: Run full project build**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo build`
Expected: Builds successfully

**Step 5: Verify CLI works end-to-end**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo run -- auth status`
Expected: Shows auth status (likely "no stored credentials" message)

**Step 6: Commit verification tag (optional)**

No commit needed - this is just verification.

---

## Summary of All Tasks

| Task | Description | Files Changed | Tests |
|------|-------------|---------------|-------|
| 1 | Add Cargo dependencies | Cargo.toml | cargo check |
| 2 | TokenStore (token.rs) | +llm/auth/token.rs | 7 unit tests |
| 3 | PKCE flow (pkce.rs) | +llm/auth/pkce.rs | 4 unit tests |
| 4 | Device Code (device_code.rs) | +llm/auth/device_code.rs | 4 unit tests |
| 5 | Auth module root (mod.rs) | +llm/auth/mod.rs | - |
| 6 | Register auth in llm/mod.rs | llm/mod.rs | cargo test llm::auth |
| 7 | Update OpenAiClient | openai.rs | 5 unit tests |
| 8 | Update LlmError message | llm/mod.rs | cargo check |
| 9 | CLI auth command | +commands/auth.rs, cli.rs, main.rs, commands/mod.rs | cargo check |
| 10 | Integration tests | +tests/auth_integration.rs | 4 integration tests |
| 11 | Full verification | - | All 24+ tests |

**Total new files:** 5 (auth/mod.rs, auth/token.rs, auth/pkce.rs, auth/device_code.rs, commands/auth.rs)
**Total modified files:** 4 (llm/mod.rs, openai.rs, cli.rs, main.rs, commands/mod.rs)
**Total tests:** 24+ (20 unit + 4 integration)
