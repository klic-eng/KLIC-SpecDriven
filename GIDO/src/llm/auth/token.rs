//! # OAuth Token Storage
//!
//! .gido/auth.json 토큰 저장/로드/갱신

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStore {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub providers: HashMap<String, ProviderAuth>,
}

fn default_version() -> u32 {
    1
}

impl Default for AuthStore {
    fn default() -> Self {
        Self {
            version: 1,
            providers: HashMap::new(),
        }
    }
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

fn storage_error(message: impl Into<String>) -> TokenError {
    TokenError::StorageError(message.into())
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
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

fn ensure_auth_parent(path: &Path) -> Result<(), TokenError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    if path_exists_no_follow(parent) {
        if is_real_dir(parent) {
            return Ok(());
        }
        return Err(storage_error(format!(
            "auth parent path is not a real directory: {}",
            parent.display()
        )));
    }

    std::fs::create_dir_all(parent).map_err(|e| storage_error(e.to_string()))?;
    if is_real_dir(parent) {
        Ok(())
    } else {
        Err(storage_error(format!(
            "auth parent path is not a real directory: {}",
            parent.display()
        )))
    }
}

fn writable_auth_file(path: &Path) -> Result<(), TokenError> {
    ensure_auth_parent(path)?;

    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(()),
        Ok(_) => Err(storage_error(format!(
            "auth path is not a real file: {}",
            path.display()
        ))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(storage_error(e.to_string())),
    }
}

fn existing_auth_file(path: &Path) -> Result<(), TokenError> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(()),
        Ok(_) => Err(storage_error(format!(
            "auth path is not a real file: {}",
            path.display()
        ))),
        Err(e) => Err(storage_error(e.to_string())),
    }
}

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
        let gido_dir = crate::gido_paths::gido_dir();
        if is_real_dir(&gido_dir) {
            Some(Self::new(gido_dir.join("auth.json")))
        } else {
            None
        }
    }

    /// provider 토큰 저장
    pub fn save(&self, provider: &str, credential: &OAuthCredential) -> Result<(), TokenError> {
        writable_auth_file(&self.path)?;

        let mut store = self.load_store().unwrap_or_default();
        store.providers.insert(
            provider.to_string(),
            ProviderAuth {
                auth_mode: "oauth".to_string(),
                access_token: credential.access_token.clone(),
                refresh_token: credential.refresh_token.clone(),
                expires_at: credential.expires_at,
                email: credential.email.clone(),
            },
        );

        let json = serde_json::to_string_pretty(&store)
            .map_err(|e| TokenError::SerializeError(e.to_string()))?;

        std::fs::write(&self.path, json).map_err(|e| TokenError::StorageError(e.to_string()))?;

        // Unix: 파일 권한 0600
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(&self.path, perms)
                .map_err(|e| TokenError::StorageError(e.to_string()))?;
        }

        // Windows: 파일 권한 제한 불가 - .gitignore 의존
        #[cfg(windows)]
        {
            eprintln!("⚠️  Windows에서는 auth.json 파일 권한을 제한할 수 없습니다. .gitignore에 포함되어 있는지 확인하세요.");
        }

        Ok(())
    }

    /// provider 토큰 로드
    pub fn load(&self, provider: &str) -> Result<OAuthCredential, TokenError> {
        let store = self.load_store()?;
        let entry = store
            .providers
            .get(provider)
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
        writable_auth_file(&self.path)?;

        let mut store = self.load_store().unwrap_or_default();
        store.providers.remove(provider);

        let json = serde_json::to_string_pretty(&store)
            .map_err(|e| TokenError::SerializeError(e.to_string()))?;
        std::fs::write(&self.path, json).map_err(|e| TokenError::StorageError(e.to_string()))?;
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
        store
            .providers
            .iter()
            .map(|(name, entry)| (name.clone(), entry.expires_at > Utc::now()))
            .collect()
    }

    fn load_store(&self) -> Result<AuthStore, TokenError> {
        existing_auth_file(&self.path)?;
        let content = std::fs::read_to_string(&self.path)
            .map_err(|e| TokenError::StorageError(e.to_string()))?;
        serde_json::from_str(&content).map_err(|e| TokenError::SerializeError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tempfile::TempDir;

    fn make_credential(hours_until_expiry: i64) -> OAuthCredential {
        OAuthCredential {
            access_token: ["test", "access", "token"].join("_"),
            refresh_token: ["test", "refresh", "token"].join("_"),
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

    #[cfg(unix)]
    #[test]
    fn save_rejects_symlinked_auth_file() {
        let tmp = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(outside.path(), "outside").unwrap();
        let path = tmp.path().join("auth.json");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();
        let store = TokenStore::new(path);

        assert!(store.save("openai", &make_credential(24)).is_err());
        assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "outside");
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_symlinked_auth_file() {
        let tmp = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"{"version":1,"providers":{"openai":{"auth_mode":"oauth","access_token":"outside","refresh_token":"outside","expires_at":"2999-01-01T00:00:00Z","email":null}}}"#,
        )
        .unwrap();
        let path = tmp.path().join("auth.json");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();
        let store = TokenStore::new(path);

        assert!(store.load("openai").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn save_rejects_symlinked_auth_parent_dir() {
        let tmp = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let auth_dir = tmp.path().join(".gido");
        std::os::unix::fs::symlink(outside.path(), &auth_dir).unwrap();
        let store = TokenStore::new(auth_dir.join("auth.json"));

        assert!(store.save("openai", &make_credential(24)).is_err());
        assert!(!outside.path().join("auth.json").exists());
    }

    #[test]
    fn test_auth_mode_token() {
        let mode_key = AuthMode::ApiKey("sk-test123".to_string());
        assert_eq!(mode_key.token(), "sk-test123");

        let mode_oauth = AuthMode::OAuth(make_credential(24));
        assert_eq!(mode_oauth.token(), "test_access_token");
    }
}
