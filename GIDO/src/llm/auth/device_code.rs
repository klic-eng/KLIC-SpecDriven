//! # OpenAI Device Authorization Flow
//!
//! Headless/서버 환경용 Device Code 인증
//! OpenAI 자체 Device Auth API 사용 (비표준 - RFC 8628 아님)
//!
//! 플로우:
//! 1. POST /api/accounts/deviceauth/usercode → device_auth_id + user_code
//! 2. 사용자가 https://auth.openai.com/codex/device 에서 user_code 입력
//! 3. POST /api/accounts/deviceauth/token (폴링) → authorization_code + code_verifier
//! 4. POST /oauth/token (토큰 교환) → access_token + refresh_token

use super::pkce::TokenResponse;
use super::{OPENAI_CLIENT_ID as CLIENT_ID, OPENAI_TOKEN_URL as TOKEN_URL};

const DEVICE_USERCODE_URL: &str = "https://auth.openai.com/deviceauth/usercode";
const DEVICE_TOKEN_URL: &str = "https://auth.openai.com/deviceauth/token";
const DEVICE_VERIFY_URL: &str = "https://auth.openai.com/codex/device";
const DEVICE_REDIRECT_URI: &str = "https://auth.openai.com/deviceauth/callback";
const DEFAULT_POLL_INTERVAL: u64 = 5;
const DEFAULT_TIMEOUT_SECS: u64 = 900; // 15 minutes

/// Device Code 에러
#[derive(Debug)]
pub enum DeviceCodeError {
    RequestFailed(String),
    Expired,
    AccessDenied,
    PollFailed(String),
    TokenExchangeFailed(String),
}

impl std::fmt::Display for DeviceCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceCodeError::RequestFailed(e) => write!(f, "Device Code 요청 실패: {}", e),
            DeviceCodeError::Expired => write!(f, "인증 코드가 만료되었습니다 (15분). 다시 시도해주세요."),
            DeviceCodeError::AccessDenied => write!(f, "접근이 거부되었습니다."),
            DeviceCodeError::PollFailed(e) => write!(f, "토큰 폴링 실패: {}", e),
            DeviceCodeError::TokenExchangeFailed(e) => write!(f, "토큰 교환 실패: {}", e),
        }
    }
}

impl std::error::Error for DeviceCodeError {}

/// Step 1 응답: device_auth_id + user_code
#[derive(Debug, serde::Deserialize)]
pub struct DeviceUserCodeResponse {
    pub device_auth_id: String,
    #[serde(alias = "usercode")]
    pub user_code: String,
    #[serde(default = "default_interval", deserialize_with = "deserialize_interval")]
    pub interval: u64,
}

fn default_interval() -> u64 { DEFAULT_POLL_INTERVAL }

/// interval이 문자열 또는 숫자로 올 수 있음
fn deserialize_interval<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de;
    struct IntervalVisitor;
    impl<'de> de::Visitor<'de> for IntervalVisitor {
        type Value = u64;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a number or string representing interval seconds")
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<u64, E> { Ok(v) }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<u64, E> { Ok(v as u64) }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<u64, E> {
            v.parse().map_err(de::Error::custom)
        }
    }
    deserializer.deserialize_any(IntervalVisitor)
}

/// Step 3 폴링 성공 응답: authorization_code + code_verifier
#[derive(Debug, serde::Deserialize)]
struct DeviceAuthResult {
    authorization_code: String,
    code_verifier: String,
    #[serde(default)]
    code_challenge: Option<String>,
}

/// HTTP 클라이언트 생성 (Cloudflare 통과용 브라우저 헤더)
fn http_client() -> reqwest::blocking::Client {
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

/// Step 1: user_code 요청
pub fn request_user_code() -> Result<DeviceUserCodeResponse, DeviceCodeError> {
    let client = http_client();
    let body = serde_json::json!({ "client_id": CLIENT_ID });

    let response = client
        .post(DEVICE_USERCODE_URL)
        .json(&body)
        .send()
        .map_err(|e| DeviceCodeError::RequestFailed(e.to_string()))?;

    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return Err(DeviceCodeError::RequestFailed(body));
    }

    response
        .json::<DeviceUserCodeResponse>()
        .map_err(|e| DeviceCodeError::RequestFailed(e.to_string()))
}

/// Step 3: 폴링으로 authorization_code 획득 후 토큰 교환
pub fn poll_and_exchange(
    device_auth_id: &str,
    user_code: &str,
    interval: u64,
) -> Result<TokenResponse, DeviceCodeError> {
    let client = http_client();
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(DEFAULT_TIMEOUT_SECS);
    let poll_interval = std::time::Duration::from_secs(interval);

    loop {
        if start.elapsed() > timeout {
            return Err(DeviceCodeError::Expired);
        }

        std::thread::sleep(poll_interval);

        let body = serde_json::json!({
            "device_auth_id": device_auth_id,
            "user_code": user_code,
        });

        let response = client
            .post(DEVICE_TOKEN_URL)
            .json(&body)
            .send()
            .map_err(|e| DeviceCodeError::PollFailed(e.to_string()))?;

        let status = response.status();

        if status.is_success() {
            // 인증 완료 → authorization_code + code_verifier 수신
            let auth_result: DeviceAuthResult = response
                .json()
                .map_err(|e| DeviceCodeError::PollFailed(e.to_string()))?;

            // authorization_code로 토큰 교환
            return exchange_device_token(
                &auth_result.authorization_code,
                &auth_result.code_verifier,
            );
        }

        // 403/404 = 아직 사용자가 인증하지 않음 (pending)
        if status.as_u16() == 403 || status.as_u16() == 404 {
            continue;
        }

        // 다른 에러
        let body = response.text().unwrap_or_default();
        return Err(DeviceCodeError::PollFailed(
            format!("HTTP {}: {}", status.as_u16(), body)
        ));
    }
}

/// Step 4: authorization_code → access_token 교환
fn exchange_device_token(code: &str, verifier: &str) -> Result<TokenResponse, DeviceCodeError> {
    let client = http_client();
    let params = [
        ("grant_type", "authorization_code"),
        ("client_id", CLIENT_ID),
        ("code", code),
        ("code_verifier", verifier),
        ("redirect_uri", DEVICE_REDIRECT_URI),
    ];

    let response = client
        .post(TOKEN_URL)
        .form(&params)
        .send()
        .map_err(|e| DeviceCodeError::TokenExchangeFailed(e.to_string()))?;

    if !response.status().is_success() {
        let body = response.text().unwrap_or_default();
        return Err(DeviceCodeError::TokenExchangeFailed(body));
    }

    response
        .json::<TokenResponse>()
        .map_err(|e| DeviceCodeError::TokenExchangeFailed(e.to_string()))
}

/// Device Code 전체 플로우 실행
pub fn run_device_code_flow() -> Result<TokenResponse, DeviceCodeError> {
    println!("🔐 Device Code 인증을 시작합니다...");

    let auth = request_user_code()?;

    println!();
    println!("📋 아래 코드를 브라우저에서 입력하세요:");
    println!();
    println!("   코드: {}", auth.user_code);
    println!("   URL:  {}", DEVICE_VERIFY_URL);
    println!();
    println!("⏳ 인증 완료를 기다리는 중... (15분 제한)");

    // 가능하면 브라우저 열기 (실패해도 무시)
    let _ = open::that(DEVICE_VERIFY_URL);

    poll_and_exchange(&auth.device_auth_id, &auth.user_code, auth.interval)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_user_code_response_deserialize() {
        let json = r#"{
            "device_auth_id": "da_abc123",
            "user_code": "ABCD-EFGH",
            "interval": 5
        }"#;

        let resp: DeviceUserCodeResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.device_auth_id, "da_abc123");
        assert_eq!(resp.user_code, "ABCD-EFGH");
        assert_eq!(resp.interval, 5);
    }

    #[test]
    fn test_device_user_code_response_alias() {
        // OpenAI API가 "usercode" (no underscore)를 반환할 수도 있음
        let json = r#"{
            "device_auth_id": "da_abc123",
            "usercode": "WXYZ-1234"
        }"#;

        let resp: DeviceUserCodeResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.user_code, "WXYZ-1234");
        assert_eq!(resp.interval, 5); // default
    }

    #[test]
    fn test_device_auth_result_deserialize() {
        let json = r#"{
            "authorization_code": "auth_code_xyz",
            "code_verifier": "verifier_abc",
            "code_challenge": "challenge_123"
        }"#;

        let resp: DeviceAuthResult = serde_json::from_str(json).unwrap();
        assert_eq!(resp.authorization_code, "auth_code_xyz");
        assert_eq!(resp.code_verifier, "verifier_abc");
        assert_eq!(resp.code_challenge, Some("challenge_123".to_string()));
    }

    #[test]
    fn test_device_user_code_response_string_interval() {
        let json = r#"{
            "device_auth_id": "da_abc123",
            "user_code": "ABCD-EFGH",
            "interval": "10"
        }"#;

        let resp: DeviceUserCodeResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.interval, 10);
    }

    #[test]
    fn test_error_display() {
        assert!(DeviceCodeError::Expired.to_string().contains("만료"));
        assert!(DeviceCodeError::AccessDenied.to_string().contains("거부"));
    }
}
