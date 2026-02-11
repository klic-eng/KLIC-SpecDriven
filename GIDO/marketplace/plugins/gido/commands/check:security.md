---
name: gido:check:security
description: OWASP Top 10, 인젝션 공격, 하드코딩된 시크릿을 포함한 보안 취약점을 스캔할 때 사용
cli_command: gido check security <path>
category: check
arguments:
  - name: path
    description: 스캔할 파일 또는 디렉토리
    required: true
    type: string
  - name: --severity
    description: 보고할 최소 심각도 (low, medium, high, critical)
    required: false
    type: string
  - name: --owasp
    description: OWASP Top 10만 확인
    required: false
    type: boolean
  - name: --secrets
    description: 하드코딩된 시크릿만 확인
    required: false
    type: boolean
  - name: --fix
    description: 안전한 이슈만 자동 수정
    required: false
    type: boolean
  - name: --verbose
    description: 라인 번호와 함께 상세 출력
    required: false
    type: boolean
examples:
  - command: gido check security src/
    description: src 디렉토리 보안 스캔
  - command: gido check security src/ --severity high
    description: 높음 및 중요 이슈만 보고
  - command: gido check security . --secrets
    description: 하드코딩된 시크릿만 스캔
related:
  - gido:check:compliance
  - gido:check:quality
  - gido:code:review
workflows:
  - name: "보안 검사 워크플로우"
    steps:
      - gido:code:create
      - gido:check:security
      - gido:code:fix
      - gido:check:compliance
---

# /gido:check:security - 보안 취약점 스캐너

## 개요

OWASP Top 10, 인젝션 공격, 하드코딩된 시크릿, 일반적인 보안 안티패턴을 포함한 보안 취약점을 스캔합니다.

**핵심 원칙**: 보안은 선택사항이 아닙니다. 취약점은 책임입니다.

## 사용 시점

**다음 경우에 사용:**
- 인증/권한 부여 구현 후
- 사용자 입력 처리 시
- 시크릿/API 키 작업 시
- 배포 전
- CI/CD 파이프라인의 보안 게이트로
- 새 의존성 설치 후

**다음 경우에 사용하지 마세요:**
- 코드 스타일만 확인 (대신 `/gido:check:quality` 사용)
- 준수만 확인 (대신 `/gido:check:compliance` 사용)

## CLI 명령어

```bash
gido check security <path> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 예 | 스캔할 파일 또는 디렉토리 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--severity` | string | 최소 심각도 (low, medium, high, critical) | low |
| `--owasp` | flag | OWASP Top 10만 확인 | false |
| `--secrets` | flag | 하드코딩된 시크릿만 확인 | false |
| `--fix` | flag | 안전한 이슈만 자동 수정 | false |
| `--verbose` | flag | 라인 번호와 함께 상세 출력 | false |

## 보안 검사

### OWASP Top 10 (2021)

| 카테고리 | 검사 | 심각도 |
|----------|-------|----------|
| **A01: 손상된 접근 제어** | 누락된 인증 확인, IDOR | CRITICAL |
| **A02: 암호화 실패** | 하드코딩된 시크릿, 약한 암호화 | CRITICAL |
| **A03: 인젝션** | SQL, NoSQL, 명령, LDAP 인젝션 | CRITICAL |
| **A04: 안전하지 않은 설계** | 누락된 보안 헤더 | HIGH |
| **A05: 보안 잘못 구성** | 기본 자격증명, 디버그 모드 | HIGH |
| **A06: 취약한 구성요소** | CVE가 있는 오래된 의존성 | HIGH |
| **A07: 인증 실패** | 약한 비밀번호 정책 | HIGH |
| **A08: 데이터 무결성** | 누락된 디지털 서명 | MEDIUM |
| **A09: 로깅 실패** | 로그의 민감한 데이터 | MEDIUM |
| **A10: SSRF** | 제한 없는 URL 가져오기 | CRITICAL |

### 추가 검사

| 카테고리 | 검사 | 심각도 |
|----------|-------|----------|
| **XSS** | 안전하지 않은 HTML 렌더링 | CRITICAL |
| **CSRF** | 누락된 CSRF 토큰 | HIGH |
| **경로 순회** | 정화되지 않은 파일 경로 | CRITICAL |
| **XXE** | XML 외부 엔티티 | CRITICAL |
| **오픈 리디렉션** | 확인되지 않은 리디렉션 | MEDIUM |

## 사용 예시

### 전체 보안 스캔

```bash
gido check security src/
```

**출력:**
```markdown
## 보안 스캔 결과

### 요약
- 스캔된 파일: 38개
- 취약점: 5개
  - CRITICAL: 2개
  - HIGH: 2개
  - MEDIUM: 1개

### 취약점 상세
| 파일 | 라인 | 카테고리 | 심각도 | 이슈 |
|------|------|----------|----------|-------|
| src/auth.rs | 42 | A02: 암호화 | CRITICAL | 하드코딩된 JWT 시크릿 |
| src/api.rs | 88 | A03: 인젝션 | CRITICAL | SQL 인젝션 위험 |
| src/db.rs | 15 | A05: 구성 | HIGH | 디버그 모드 활성화 |
| src/user.rs | 23 | A07: 인증 | HIGH | 약한 비밀번호 정책 |
| src/log.rs | 56 | A09: 로깅 | MEDIUM | 로그의 민감한 데이터 |

### 수정
1. src/auth.rs:42 - `std::env::var("JWT_SECRET")` 사용
2. src/api.rs:88 - 매개변수화된 쿼리 사용
3. src/db.rs:15 - 프로덕션에서 디버그 비활성화
4. src/user.rs:23 - 최소 12자, 대소문자 혼합 강제
5. src/log.rs:56 - 로그에서 비밀번호 제거
```

### 높음 심각도만

```bash
gido check security src/ --severity high
```

### OWASP Top 10만

```bash
gido check security src/ --owasp
```

### 시크릿만 스캔

```bash
gido check security . --secrets
```

다음을 스캔합니다:
- API 키 (`sk-`, `AIza`, `ghp_`)
- 비밀번호 (`password =`, `pass =`)
- 토큰 (`token =`, `bearer `)
- 인증서 (`-----BEGIN PRIVATE KEY-----`)
- 데이터베이스 URL (`mongodb://`, `postgres://`)

### 안전한 이슈 자동 수정

```bash
gido check security . --fix
```

민감한 데이터가 있는 console.log 같은 안전한 이슈를 자동 수정합니다.

## 취약점 패턴

### SQL 인젝션

```rust
// 취약함
let query = format!("SELECT * FROM users WHERE id = {}", user_input);

// 안전함
let query = "SELECT * FROM users WHERE id = $1";
client.query_one(query, &[&user_input]).await?;
```

### 명령 인젝션

```rust
// 취약함
let output = Command::new("sh")
    .arg("-c")
    .arg(format!("ls {}", user_input))
    .output()?;

// 안전함
let output = Command::new("ls")
    .arg(sanitized_path)
    .output()?;
```

### XSS

```tsx
// 취약함
<div dangerouslySetInnerHTML={{__html: userInput}} />

// 안전함
import DOMPurify from 'dompurify';
<div dangerouslySetInnerHTML={{__html: DOMPurify.sanitize(userInput)}} />
```

### 하드코딩된 시크릿

```rust
// 취약함
const API_KEY: &str = "sk-proj-abc123...";
let jwt_secret = "my-secret-key";

// 안전함
let api_key = std::env::var("OPENAI_API_KEY")
    .expect("OPENAI_API_KEY must be set");
let jwt_secret = std::env::var("JWT_SECRET")
    .expect("JWT_SECRET must be set");
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:check:compliance` | 헌법 준수 |
| `/gido:check:quality` | 코드 품질 분석 |
| `/gido:code:review` | 보안 검사 후 코드 리뷰 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:security"]
    B -->|통과| C["/gido:check:compliance"]
    B -->|실패| D["/gido:code:fix"]
    C --> E["/gido:verify"]
```

## 팁

- **조기 스캔**: 개발 중 보안 검사 실행
- **중요 먼저 수정**: 심각도별 우선순위
- **--fix 사용**: 안전한 이슈 자동 수정
- **의존성 확인**: CVE를 위해 정기 실행
- **시크릿 검토**: 키/토큰 절대 커밋 금지

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "너무 많은 오탐" | --severity 임계값 조정 |
| "자동 수정 불가" | 보안 이슈는 수동 검토 필요 |
| "누락된 취약점" | 포함할 패턴 보고 |
| "느린 스캔" | 집중 스캔을 위해 --owasp 사용 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 취약점 없음 | 모두 안전 |
| 1 | CRITICAL 취약점 | 수정 필수 |
| 2 | HIGH 취약점 | 수정 권장 |
| 3 | 경로를 찾을 수 없음 | 경로 확인 |
| 4 | 유효하지 않은 심각도 | low, medium, high, critical 사용 |

## OWASP Top 10 참고

### A01: 손상된 접근 제어

```rust
// 취약함: IDOR
pub async fn get_user(user_id: usize) -> User {
    // 현재 사용자가 이 프로필을 소유하는지 확인 없음
    db.get_user(user_id).await
}

// 안전함: 소유권 확인 추가
pub async fn get_user(current_user: User, user_id: usize) -> Result<User> {
    if current_user.id != user_id && !current_user.is_admin {
        return Err(Error::Forbidden);
    }
    Ok(db.get_user(user_id).await)
}
```

### A02: 암호화 실패

```rust
// 취약함: 약한 알고리즘
use md5;

// 안전함: 강력한 해싱
use sha2::{Sha256, Digest};
let hash = Sha256::digest(password.as_bytes());

// 취약함: 하드코딩된 IV
let iv = [0u8; 16];

// 안전함: 랜덤 IV
let iv = rand::thread_rng().gen::<[u8; 16]>();
```

### A03: 인젝션

```rust
// 취약함: NoSQL 인젝션
let query = doc! { "name": user_input };

// 안전함: 타입 안전 쿼리
use bson::{doc, Bson};
let query = doc! { "name": Bson::String(user_input.clone()) };
```

### A07: 인증 실패

```rust
// 약함: 간단한 비밀번호 확인
if password.len() < 6 { return Err(Error::WeakPassword); }

// 강력함: 포괄적 정책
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

## CI/CD 통합

```yaml
# .github/workflows/security.yml
name: 보안 스캔
on: [pull_request]
jobs:
  security:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO 보안 스캔
        run: |
          cargo install gido
          gido check security src/ --severity high
```

## 보안 체크리스트

커밋 전:
- [ ] 하드코딩된 시크릿 없음 (키, 토큰, 비밀번호)
- [ ] SQL 인젝션 보호 (매개변수화된 쿼리)
- [ ] XSS 보호 (입력 정제, 출력 인코딩)
- [ ] CSRF 보호 (토큰)
- [ ] 보호된 엔드포인트의 인증 확인
- [ ] 권한 확인 (사용자가 자신의 데이터만 접근)
- [ ] 모든 사용자 입력의 입력 검증
- [ ] 오류 메시지가 민감한 정보 유출 안 함
- [ ] 보안 헤더 구성됨
- [ ] 의존성 최신 (알려진 CVE 없음)
