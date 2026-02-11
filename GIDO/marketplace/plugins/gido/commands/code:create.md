---
name: gido:code:create
description: TDD 방법론으로 스펙에서 코드 생성 시 사용, 요구사항에서 구현 생성
cli_command: gido code create <spec>
category: code
arguments:
  - name: spec
    description: 코드를 생성할 스펙 이름
    required: true
    type: string
  - name: --tier
    description: 대상 티어 (mvp|core|product|rfp)
    required: false
    type: string
  - name: --task
    description: 특정 작업만 구현
    required: false
    type: string
  - name: --continue
    description: 이전 구현 계속
    required: false
    type: boolean
examples:
  - command: gido code create user-auth
    description: 사용자 인증 스펙용 코드 생성
  - command: gido code create payment-gateway --tier mvp
    description: MVP 티어만 구현
related:
  - gido:spec
  - gido:tdd
  - gido:code:review
  - gido:verify
workflows:
  - name: "코드 생성 워크플로우"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:code:create - 스펙에서 코드 (TDD 생성)

## 개요

테스트 주도 개발을 사용하여 스펙 요구사항에서 구현 코드를 생성합니다. "기도" (prayer/spec)를 "아멘" (amen/code)으로 변환합니다.

**핵심 원칙**: 모든 프로덕션 코드 라인은 해당 테스트와 요구사항을 가집니다.

> **아멘(Amen)** = 코드 생성/구현 (스펙의 현현)

## 사용 시점

**다음 경우에 사용:**
- 검증된 스펙에서 기능 구현
- 요구사항을 테스트 코드로 변환
- 스펙 요구사항에 대한 TDD 사이클 실행
- 이전 구현 계속

**다음 경우에는 사용하지 마세요:**
- 스펙이 아직 검증되지 않음 (먼저 `/gido:check:spec` 사용)
- 스펙이 존재하지 않음 (먼저 `/gido:project:init` 사용)
- 단순 코드 분석만 필요 (대신 `/gido:code:analyze` 사용)

## CLI 명령어

```bash
gido code create <spec> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `spec` | string | 예 | 스펙 이름 (`.gido/specs/`에 존재해야 함) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--tier` | string | 대상 티어 (mvp, core, product, rfp) | mvp |
| `--task` | string | 특정 작업만 구현 | 모든 작업 |
| `--continue` | flag | 마지막 위치에서 계속 | false |

## 실행 흐름

```
┌─────────────────────────────────────┐
│  1. 스펙 로드 및 검증               │
│  .gido/specs/{spec}/requirements.md │
│  /gido:check:spec 자동 실행          │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  2. 작업 분해                        │
│  MUST/SHALL 요구사항 파싱            │
│  tasks.md 생성/업데이트              │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  3. TDD 구현                         │
│  각 요구사항마다:                    │
│    - RED: 실패하는 테스트 작성      │
│    - GREEN: 최소 구현               │
│    - REFACTOR: 품질 개선            │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  4. 검증                             │
│  모든 테스트 통과                    │
│  커버리지 ≥ 80%                      │
│  스펙 요구사항 충족                  │
└─────────────────────────────────────┘
```

## 사용 예시

### 전체 기능 구현

```bash
gido code create user-auth
```

**출력:**
```markdown
## 코드 생성: user-auth

### 스펙 분석
- 발견된 요구사항: 12 (9 MUST, 3 SHOULD)
- 대상 티어: MVP (✅)
- 예상 작업: 8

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

### 티어별 구현

```bash
# MVP만 (최소 실행 가능)
gido code create user-auth --tier mvp

# 핵심 기능 (첫 번째 릴리스)
gido code create user-auth --tier core

# 모든 티어
gido code create user-auth --tier product
```

### 단일 작업 구현

```bash
gido code create user-auth --task 2.1
```

지정된 작업만 구현합니다 (집중 작업에 유용).

### 이전 작업 계속

```bash
gido code create --continue
```

미완료된 마지막 작업부터 다시 시작합니다.

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | requirements.md에 있는 기능만 구현 |
| **K-TDD-001** | CRITICAL | 프로덕션 코드 전에 실패하는 테스트 작성 |
| **K-TDD-002** | CRITICAL | 테스트 없이 머지 금지 |
| **K-SEC-001** | CRITICAL | 하드코딩된 시크릿 없음 |

## TDD 프로세스 상세

### 각 요구사항마다

1. **요구사항 파싱**
   ```markdown
   G-SFR-AUTH-001: WHEN 사용자가 유효한 자격증명을 제출하면
   THE SYSTEM SHALL JWT 토큰 발급 (MUST)
   ```

2. **RED - 테스트 작성**
   ```rust
   #[test]
   fn test_issue_jwt_on_valid_credentials() {
       let user = create_test_user();
       let response = auth::login(&user.email, &user.password);
       assert!(response.token.is_some());
       assert_eq!(response.status, StatusCode::OK);
   }
   ```

3. **테스트 실패 확인**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # 예상: panic! 또는 assertion 실패
   ```

4. **GREEN - 최소 구현**
   ```rust
   pub fn login(email: &str, password: &str) -> Response {
       if validate(email, password) {
           Response { token: Some(jwt::generate()), status: OK }
       } else {
           Response { token: None, status: UNAUTHORIZED }
       }
   }
   ```

5. **테스트 통과 확인**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # 예상: PASS
   ```

6. **REFACTOR - 개선**
   - 함수 추출
   - 네이밍 개선
   - 문서화 추가
   - 테스트 통과 유지

## 생성된 파일 구조

```
src/
├── models/
│   └── user.rs           # 사용자 데이터 모델
├── services/
│   └── auth.rs           # 인증 로직
├── api/
│   └── auth.rs           # API 엔드포인트
└── middleware/
    └── auth.rs           # JWT 검증

tests/
├── auth_test.rs         # 통합 테스트
└── models/
    └── user_test.rs     # 단위 테스트
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:spec` | 스펙 요구사항 작성/편집 |
| `/gido:check:spec` | 구현 전 스펙 검증 |
| `/gido:tdd` | 수동 TDD 사이클 실행 |
| `/gido:code:review` | 생성된 코드 검토 |
| `/gido:verify` | 구현 완전성 검증 |
| `/gido:check:quality` | 코드 품질 확인 |
| `/gido:analyze:gap` | 스펙 vs 코드 갭 확인 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:check:spec"]
    B --> C["/gido:code:create"]
    C --> D["/gido:tdd"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

## 팁

- **먼저 검증**: 구현 전 항상 `/gido:check:spec` 실행
- **MVP로 시작**: MVP 티어를 먼저 구현하고 기능을 점진적으로 추가
- **한 번에 하나**: 다음 작업 전 RED-GREEN-REFACTOR 완료
- **테스트 실패 확인**: RED 검증을 건너뛰지 마세요
- **테스트 통과 유지**: REFACTOR에서 실패하는 테스트를 즉시 수정

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "스펙을 찾을 수 없음" | `.gido/specs/{name}/requirements.md` 존재 확인 |
| "검증 실패" | `/gido:check:spec {name}` 실행 후 EARS/RFC 문제 수정 |
| "테스트가 실패하지 않음" | 기능이 이미 구현되었는지 확인 |
| "코드를 생성할 수 없음" | 스펙에 유효한 MUST/SHALL 요구사항이 있는지 확인 |
| "커버리지가 너무 낮음" | REFACTOR 단계에 엣지 케이스 테스트 추가 |

## 사용 중단된 명령어

```bash
# 이전 명령어 (사용 중단되었지만 여전히 작동)
gido amen <spec>

# 새 명령어 (권장)
gido code create <spec>
```
