## Execution Flow

```
┌─────────────────────────────────────┐
│  1. SPEC LOAD & VALIDATION         │
│  Load .gido/specs/{spec}/requirements.md │
│  Run /gido:check:spec automatically  │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  2. TASK BREAKDOWN                  │
│  Parse MUST/SHALL requirements      │
│  Create/update tasks.md             │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  3. TDD IMPLEMENTATION              │
│  For each requirement:              │
│    - RED: Write failing test       │
│    - GREEN: Minimal implementation  │
│    - REFACTOR: Improve quality      │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  4. VERIFICATION                    │
│  All tests pass                     │
│  Coverage ≥ 80%                     │
│  Spec requirements met              │
└─────────────────────────────────────┘
```

## 코드 생성: user-auth

### 스펙 분석
- 발견된 요구사항: 12개 (MUST 9개, SHOULD 3개)
- 대상 티어: MVP (✅)
- 예상 작업: 8개

### 작업 분해
- [ ] 1.1 사용자 모델 (G-SFR-AUTH-001)
- [ ] 1.2 비밀번호 해싱 (G-SFR-AUTH-002)
- [ ] 1.3 JWT 생성 (G-SFR-AUTH-003)
- [ ] 2.1 로그인 API (G-SFR-API-001)
- [ ] 2.2 로그아웃 API (G-SFR-API-002)
- [ ] 3.1 토큰 검증 미들웨어 (G-SFR-SER-001)

### TDD 사이클 시작
작업: 1.1 사용자 모델
[RED] 테스트 작성 중...
[GREEN] 구현 중...
[REFACTOR] 품질 검사 중...
✅ 완료

다음: 1.2 비밀번호 해싱
```

### Tier-Specific Implementation

```bash
# MVP only (minimum viable)
gido code create user-auth --tier mvp

# Core features (first release)
gido code create user-auth --tier core

# All tiers
gido code create user-auth --tier product
```

### Single Task Implementation

```bash
gido code create user-auth --task 2.1
```

Implements only the specified task (useful for focused work).

### Continue Previous Work

```bash
gido code create --continue
```

Resumes from the last incomplete task.

## Constitution Compliance

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | Only implement features in requirements.md |
| **K-TDD-001** | CRITICAL | Write failing test before production code |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |

## TDD Process Details

### For Each Requirement

1. **Parse Requirement**
   ```markdown
   G-SFR-AUTH-001: WHEN user submits valid credentials
   THE SYSTEM SHALL issue JWT token (MUST)
   ```

2. **RED - Write Test**
   ```rust
   #[test]
   fn test_issue_jwt_on_valid_credentials() {
       let user = create_test_user();
       let response = auth::login(&user.email, &user.password);
       assert!(response.token.is_some());
       assert_eq!(response.status, StatusCode::OK);
   }
   ```

3. **Verify Test Fails**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # Expected: panic! or assertion failure
   ```

4. **GREEN - Minimal Implementation**
   ```rust
   pub fn login(email: &str, password: &str) -> Response {
       if validate(email, password) {
           Response { token: Some(jwt::generate()), status: OK }
       } else {
           Response { token: None, status: UNAUTHORIZED }
       }
   }
   ```

5. **Verify Test Passes**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # Expected: PASS
   ```

6. **REFACTOR - Improve**
   - Extract functions
   - Improve naming
   - Add documentation
   - Keep tests green

## Generated Files Structure

```
src/
├── models/
│   └── user.rs           # User data model
├── services/
│   └── auth.rs           # Authentication logic
├── api/
│   └── auth.rs           # API endpoints
└── middleware/
    └── auth.rs           # JWT validation

tests/
├── auth_test.rs         # Integration tests
└── models/
    └── user_test.rs     # Unit tests
```

## Workflow Context

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:check:spec"]
    B --> C["/gido:code:create"]
    C --> D["/gido:tdd"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

## Deprecated Commands

```bash
# Old command (deprecated, still works)
gido amen <spec>

# New command (preferred)
gido code create <spec>
```

