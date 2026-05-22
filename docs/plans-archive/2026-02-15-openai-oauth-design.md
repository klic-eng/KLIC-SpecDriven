# OpenAI OAuth + API Key Support Design

**Date**: 2026-02-15
**Status**: Approved

## Summary

Add OpenAI OAuth (PKCE + Device Code) authentication alongside existing API Key support to GIDO CLI. Users can authenticate via `gido auth login openai` using browser-based PKCE or headless Device Code flow, with tokens stored in `.gido/auth.json`.

## Authentication Architecture

### Two Auth Modes

1. **API Key** (existing): `OPENAI_API_KEY` environment variable
2. **OAuth** (new): OpenAI Codex OAuth 2.0 PKCE / Device Code Grant

### Priority: OAuth > API Key

When both are available, OAuth token takes precedence. This allows users to use ChatGPT Plus/Pro subscriptions without managing API keys.

### OAuth PKCE Flow (Browser)

1. `gido auth login openai` executes
2. Generate PKCE `code_verifier` (32 random bytes) and `code_challenge` (SHA-256)
3. Open browser to `https://auth.openai.com/oauth/authorize` with:
   - `client_id`: `app_EMoamEEZ73f0CkXaXp7hrann` (OpenAI Codex public client)
   - `response_type`: `code`
   - `code_challenge_method`: `S256`
   - `redirect_uri`: `http://127.0.0.1:9119/auth/callback`
4. Start local HTTP server on `127.0.0.1:9119`
5. Receive authorization code via callback
6. Exchange code for tokens at `https://auth.openai.com/oauth/token`
7. Store tokens in `.gido/auth.json`

### Device Code Flow (Headless)

1. `gido auth login openai --device` executes
2. POST to device authorization endpoint
3. Display `user_code` and `verification_url` in terminal
4. Poll token endpoint every 5 seconds until authorized or expired (15 min)
5. Store tokens in `.gido/auth.json`

### Token Refresh

- Check `expires_at` before each API call
- Auto-refresh using `refresh_token` at `https://auth.openai.com/oauth/token`
- On refresh failure, prompt user to re-login

## File Structure

```
GIDO/src/
├── llm/
│   ├── auth/
│   │   ├── mod.rs           # AuthManager, AuthMode enum
│   │   ├── pkce.rs          # PKCE flow: verifier, local HTTP callback
│   │   ├── device_code.rs   # Device Authorization Grant: polling
│   │   └── token.rs         # TokenStore: .gido/auth.json CRUD
│   ├── openai.rs            # OpenAiClient with AuthMode branching
│   └── mod.rs               # LlmClient integration
├── commands/
│   └── auth.rs              # gido auth login/logout/status handlers
└── cli.rs                   # Auth subcommand definitions
```

## Data Format

### .gido/auth.json

```json
{
  "openai": {
    "auth_mode": "oauth",
    "access_token": "eyJ...",
    "refresh_token": "rt_...",
    "expires_at": "2026-02-23T10:00:00Z",
    "email": "user@example.com"
  }
}
```

File permissions: `0600` (owner read/write only).
Automatically added to `.gitignore`.

## Key Types

### AuthMode

```rust
pub enum AuthMode {
    ApiKey(String),
    OAuth(OAuthCredential),
}
```

### OAuthCredential

```rust
pub struct OAuthCredential {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub email: Option<String>,
}
```

### AuthError

```rust
pub enum AuthError {
    TokenExpired,
    RefreshFailed(String),
    BrowserOpenFailed,
    CallbackTimeout,
    DeviceCodeExpired,
    InvalidGrant(String),
    StorageError(String),
}
```

## OpenAiClient Changes

```rust
impl OpenAiClient {
    pub fn from_env() -> Result<Self, OpenAiError> {
        // 1. Check .gido/auth.json for OAuth token (auto-refresh if expired)
        // 2. Fall back to OPENAI_API_KEY env var
        // 3. Error if neither available
    }

    pub fn is_available() -> bool {
        TokenStore::has_valid_token("openai") || Self::load_api_key().is_some()
    }

    pub fn send_message(&self, prompt: &str) -> Result<String, OpenAiError> {
        // Authorization header uses either OAuth token or API key
        // format!("Bearer {}", self.auth_mode.token())
    }
}
```

## CLI Commands

```
gido auth login <provider>           # Browser PKCE login
gido auth login <provider> --device  # Device Code login
gido auth logout <provider>          # Delete stored token
gido auth status                     # Show all provider auth status
```

## Security (K-SEC Compliance)

1. `auth.json` auto-added to `.gitignore` (K-SEC-001)
2. File permissions set to `0600`
3. Tokens never logged or printed
4. PKCE `code_verifier` kept in memory only
5. PII filter pipeline unchanged (K-LAW compliance)

## Testing Strategy

| Layer | What | How |
|-------|------|-----|
| `token.rs` | Serialize/deserialize, expiry check, refresh | Unit tests with mock data |
| `pkce.rs` | Verifier/challenge generation, URL construction | Unit tests |
| `device_code.rs` | Polling logic, timeout handling | Unit tests with mock HTTP |
| `openai.rs` | AuthMode branching, priority (OAuth > ApiKey) | Unit tests |
| Integration | Full OAuth flow | `#[ignore]` tests, manual verification |

## References

- [OpenAI Codex Auth](https://developers.openai.com/codex/auth/)
- [OpenCode Providers](https://opencode.ai/docs/providers/)
- [OpenCode OAuth PR #8536](https://github.com/anomalyco/opencode/pull/8536)
- [RFC 7636 - PKCE](https://tools.ietf.org/html/rfc7636)
- [RFC 8628 - Device Authorization Grant](https://tools.ietf.org/html/rfc8628)
