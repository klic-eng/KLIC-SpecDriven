---
name: check:security
description: OWASP Top 10 기반 보안 취약점 검사
cli_command: gido check security <path>
category: check
arguments:
  - name: path
    description: File or directory to scan
    required: true
    type: string
  - name: --severity
    description: Minimum severity to report (low, medium, high, critical)
    required: false
    type: string
  - name: --owasp
    description: Check OWASP Top 10 only
    required: false
    type: boolean
  - name: --secrets
    description: Check hardcoded secrets only
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix safe issues only
    required: false
    type: boolean
  - name: --verbose
    description: Detailed output with line numbers
    required: false
    type: boolean
examples:
  - command: gido check security src/
    description: Security scan on src directory
  - command: gido check security src/ --severity high
    description: Report only high and critical issues
  - command: gido check security . --secrets
    description: Scan for hardcoded secrets only
related:
  - gido:check:compliance
  - gido:check:quality
  - gido:code:review
workflows:
  - name: "Security Check Workflow"
    steps:
      - gido:code:create
      - gido:check:security
      - gido:code:fix
      - gido:check:compliance
---

# /gido:check:security - Security Vulnerability Scanner

## Overview

Scan code for security vulnerabilities including OWASP Top 10, injection attacks, hardcoded secrets, and common security anti-patterns.

**Core principle**: Security is not optional. Vulnerabilities are liabilities.

## Evidence Requirements

모든 보안 판단은 반드시 관측 가능한 근거와 함께 제시한다.
가능한 근거는 코드 패턴, 입력 흐름, 설정 상태, 의존성 정보, 실행 결과로 제한한다.

근거가 불충분한 경우 취약점으로 단정하지 않고, "가능성", "추정", "추가 검증 필요"로 낮춰 표현한다.

## When to Use

**Use when:**
- After implementing authentication/authorization
- Handling user input
- Working with secrets/API keys
- Before deployment
- In CI/CD pipeline as security gate
- After installing new dependencies

**Don't use when:**
- Just checking code style (use `/gido:check:quality` instead)
- Compliance focused only (use `/gido:check:compliance` instead)

## Output Format

보안 검사 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 코드, 설정, 입력 흐름, 또는 결과가 근거인지
2. **Rebuttal / Limits** — 이 판단이 틀릴 수 있는 조건, 추가 검증 필요 사항
3. **Conclusion** — 최종 위험 판단과 권장 조치

## Counter-Check

각 HIGH 이상 판단에 대해, "이 판단이 과잉탐지(false positive)일 가능성은 무엇인가?"를 한 번 이상 검토한다.
반례가 충분하면 확신도를 낮추거나 결과를 보류한다.

## CLI Command

```bash
gido check security <path> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `path` | string | Yes | File or directory to scan |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--severity` | string | Minimum severity (low, medium, high, critical) | low |
| `--owasp` | flag | Check OWASP Top 10 only | false |
| `--secrets` | flag | Check hardcoded secrets only | false |
| `--fix` | flag | Auto-fix safe issues only | false |
| `--verbose` | flag | Detailed output with line numbers | false |

## Security Checks

### OWASP Top 10 (2021)

| Category | Check | Severity |
|----------|-------|----------|
| **A01: Broken Access Control** | Missing auth checks, IDOR | CRITICAL |
| **A02: Cryptographic Failures** | Hardcoded secrets, weak crypto | CRITICAL |
| **A03: Injection** | SQL, NoSQL, Command, LDAP injection | CRITICAL |
| **A04: Insecure Design** | Missing security headers | HIGH |
| **A05: Security Misconfiguration** | Default credentials, debug mode | HIGH |
| **A06: Vulnerable Components** | Outdated dependencies with CVEs (이중 시점 검색 필수) | HIGH |
| **A07: Auth Failures** | Weak password policies | HIGH |
| **A08: Data Integrity** | Missing digital signatures | MEDIUM |
| **A09: Logging Failures** | Sensitive data in logs | MEDIUM |
| **A10: SSRF** | Unrestricted URL fetch | CRITICAL |

### Additional Checks

| Category | Check | Severity |
|----------|-------|----------|
| **XSS** | Unsafe HTML rendering | CRITICAL |
| **CSRF** | Missing CSRF tokens | HIGH |
| **Path Traversal** | Unsanitized file paths | CRITICAL |
| **XXE** | XML external entities | CRITICAL |
| **Open Redirect** | Unvalidated redirects | MEDIUM |

## Usage Examples

### Full Security Scan

```bash
gido check security src/
```

**출력:**
```markdown
## 보안 스캔 결과

### 요약
- 스캔된 파일: 38개
- 취약점: 5건
  - 치명적: 2건
  - 높음: 2건
  - 중간: 1건

### 취약점 상세
| 파일 | 줄 | 카테고리 | 심각도 | 이슈 |
|------|------|----------|----------|-------|
| src/auth.rs | 42 | A02: 암호화 | 치명적 | 하드코딩된 JWT 시크릿 |
| src/api.rs | 88 | A03: 인젝션 | 치명적 | SQL 인젝션 위험 |
| src/db.rs | 15 | A05: 설정 | 높음 | 디버그 모드 활성화 |
| src/user.rs | 23 | A07: 인증 | 높음 | 약한 비밀번호 정책 |
| src/log.rs | 56 | A09: 로깅 | 중간 | 로그에 민감 데이터 포함

### 수정 조치
1. src/auth.rs:42 - `std::env::var("JWT_SECRET")` 사용
2. src/api.rs:88 - 파라미터화된 쿼리 사용
3. src/db.rs:15 - 프로덕션에서 디버그 비활성화
4. src/user.rs:23 - 최소 12자, 대소문자混同 강제
5. src/log.rs:56 - 로그에서 비밀번호 제거
```

### High Severity Only

```bash
gido check security src/ --severity high
```

### OWASP Top 10 Only

```bash
gido check security src/ --owasp
```

### Secrets Scan Only

```bash
gido check security . --secrets
```

Scans for:
- API keys (`sk-`, `AIza`, `ghp_`)
- Passwords (`password =`, `pass =`)
- Tokens (`token =`, `bearer `)
- Certificates (`-----BEGIN PRIVATE KEY-----`)
- Database URLs (`mongodb://`, `postgres://`)

### Auto-Fix Safe Issues

```bash
gido check security . --fix
```

Auto-fixes safe issues like console.log with sensitive data.

## Vulnerability Patterns

### SQL Injection

```rust
// VULNERABLE
let query = format!("SELECT * FROM users WHERE id = {}", user_input);

// SAFE
let query = "SELECT * FROM users WHERE id = $1";
client.query_one(query, &[&user_input]).await?;
```

### Command Injection

```rust
// VULNERABLE
let output = Command::new("sh")
    .arg("-c")
    .arg(format!("ls {}", user_input))
    .output()?;

// SAFE
let output = Command::new("ls")
    .arg(sanitized_path)
    .output()?;
```

### XSS

```tsx
// VULNERABLE
<div dangerouslySetInnerHTML={{__html: userInput}} />

// SAFE
import DOMPurify from 'dompurify';
<div dangerouslySetInnerHTML={{__html: DOMPurify.sanitize(userInput)}} />
```

### Hardcoded Secrets

```rust
// VULNERABLE
const API_KEY: &str = "sk-proj-abc123...";
let jwt_secret = "my-secret-key";

// SAFE
let api_key = std::env::var("OPENAI_API_KEY")
    .expect("OPENAI_API_KEY must be set");
let jwt_secret = std::env::var("JWT_SECRET")
    .expect("JWT_SECRET must be set");
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:compliance` | Constitution compliance |
| `/gido:check:quality` | Code quality analysis |
| `/gido:code:review` | Review code after security check |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:security"]
    B -->|PASS| C["/gido:check:compliance"]
    B -->|FAIL| D["/gido:code:fix"]
    C --> E["/gido:verify"]
```

## Tips

- **Scan Early**: Security checks during development
- **Fix CRITICAL First**: Prioritize by severity
- **Use --fix**: Auto-fix safe issues
- **Check Dependencies**: Run regularly for CVEs
- **Dual-Perspective Search**: 의존성 보안 검사 시 이중 시점 검색 수행
  - 실무적: "{crate/package} security best practices"
  - 비판적: "{crate/package} CVE vulnerability advisory"
  - `cargo audit` / `npm audit` 결과와 웹 검색 결과를 교차 검증
- **Review Secrets**: Never commit keys/tokens

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Too many false positives" | Adjust --severity threshold |
| "Can't auto-fix" | Security issues require manual review |
| "Missing vulnerability" | Report pattern for inclusion |
| "Slow scan" | Use --owasp for focused scan |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | No vulnerabilities | All clear |
| 1 | CRITICAL vulnerabilities | Must fix |
| 2 | HIGH vulnerabilities | Should fix |
| 3 | Path not found | Check path |
| 4 | Invalid severity | Use low, medium, high, or critical |

## OWASP Top 10 Reference

### A01: Broken Access Control

```rust
// VULNERABLE: IDOR
pub async fn get_user(user_id: usize) -> User {
    // No check if current user owns this profile
    db.get_user(user_id).await
}

// SAFE: Add ownership check
pub async fn get_user(current_user: User, user_id: usize) -> Result<User> {
    if current_user.id != user_id && !current_user.is_admin {
        return Err(Error::Forbidden);
    }
    Ok(db.get_user(user_id).await)
}
```

### A02: Cryptographic Failures

```rust
// VULNERABLE: Weak algorithm
use md5;

// SAFE: Strong hashing
use sha2::{Sha256, Digest};
let hash = Sha256::digest(password.as_bytes());

// VULNERABLE: Hardcoded IV
let iv = [0u8; 16];

// SAFE: Random IV
let iv = rand::thread_rng().gen::<[u8; 16]>();
```

### A03: Injection

```rust
// VULNERABLE: NoSQL injection
let query = doc! { "name": user_input };

// SAFE: Type-safe queries
use bson::{doc, Bson};
let query = doc! { "name": Bson::String(user_input.clone()) };
```

### A07: Authentication Failures

```rust
// WEAK: Simple password check
if password.len() < 6 { return Err(Error::WeakPassword); }

// STRONG: Comprehensive policy
if !password_meets_policy(&password) {
    return Err(Error::WeakPassword);
}

fn password_meets_policy(pw: &str) -> bool {
    pw.len() >= 12 &&
    pw.chars().any(|c| c.is_uppercase()) &&
    pw.chars().any(|c| c.is_lowercase()) &&
    pw.chars().any(|c| c.is_ascii_digit()) &&
    pw.chars().any(|c| "!@#$%^&*()".contains(c))
}
```

## CI/CD Integration

```yaml
# .github/workflows/security.yml
name: Security Scan
on: [pull_request]
jobs:
  security:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO Security Scan
        run: |
          cargo install gido
          gido check security src/ --severity high
```

## Security Checklist

Before committing:
- [ ] No hardcoded secrets (keys, tokens, passwords)
- [ ] SQL injection protection (parameterized queries)
- [ ] XSS protection (input sanitization, output encoding)
- [ ] CSRF protection (tokens)
- [ ] Authentication checks on protected endpoints
- [ ] Authorization checks (user can only access their data)
- [ ] Input validation on all user inputs
- [ ] Error messages don't leak sensitive information
- [ ] Security headers configured
- [ ] Dependencies up to date (no known CVEs)
