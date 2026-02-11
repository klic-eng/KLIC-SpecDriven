---
name: gido:analyze:mapping
description: 스펙-코드 매핑을 보고 요구사항이 구현된 위치를 찾을 때 사용
cli_command: gido analyze mapping [options]
category: analyze
arguments:
  - name: --spec
    description: 스펙 이름으로 필터링
    required: false
    type: string
  - name: --code
    description: 코드 파일 경로로 필터링
    required: false
    type: string
  - name: --requirement
    description: 요구사항 ID로 필터링
    required: false
    type: string
  - name: --output
    description: 매핑을 파일로 내보내기
    required: false
    type: string
examples:
  - command: gido analyze mapping --spec user-auth
    description: user-auth 스펙의 모든 매핑 표시
  - command: gido analyze mapping --code src/auth.rs
    description: auth.rs가 구현한 요구사항 표시
  - command: gido analyze mapping --requirement G-SFR-001
    description: G-SFR-001이 구현된 위치 찾기
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:code:create
  - gido:code:review
workflows:
  - name: "매핑 조회 워크플로우"
    steps:
      - gido:analyze:mapping
      - 구현 위치 검토
      - 코드로 이동
      - 검증 또는 업데이트
---

# /gido:analyze:mapping - 스펙-코드 매핑 뷰어

## 개요

스펙-코드 매핑을 보고 쿼리합니다. 요구사항이 구현된 위치와 어떤 코드가 어떤 요구사항을 구현하는지 찾습니다.

**핵심 원칙**: 모든 요구사항은 코드에 매핑되어야 합니다. 모든 코드는 요구사항에 매핑되어야 합니다.

## 사용 시점

**다음 경우에 사용:**
- 요구사항이 구현된 위치 찾기
- 코드 파일이 구현하는 것 이해
- 코드 탐색
- 리팩토링 전
- 문서 생성

**다음 경우에는 사용하지 마세요:**
- 스펙만 보려는 경우 (대신 `/gido:spec` 사용)
- 빠른 품질 확인 (대신 `/gido:check:quality` 사용)

## CLI 명령어

```bash
gido analyze mapping [options]
```

## 인자

위치 인자 없음. 모든 옵션이 필터입니다.

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--spec` | string | 스펙 이름으로 필터링 | 모든 스펙 |
| `--code` | string | 코드 파일 경로로 필터링 | 모든 파일 |
| `--requirement` | string | 요구사항 ID로 필터링 | 모든 요구사항 |
| `--output` | string | 매핑을 파일로 내보내기 | stdout |

## 쿼리 타입

### 1. 스펙 기반 매핑

스펙의 모든 요구사항과 구현 위치 표시:

```bash
gido analyze mapping --spec user-auth
```

**출력:**
```markdown
## 매핑: user-auth

### 요구사항

| ID | 티어 | 요구사항 | 구현 | 상태 |
|----|------|---------|---------|------|
| G-SFR-AUTH-001 | MVP | JWT 사용자 로그인 | src/auth/login.rs:42 | ✅ |
| G-SFR-AUTH-002 | MVP | 비밀번호 해싱 | src/auth/hash.rs:15 | ✅ |
| G-SFR-API-001 | MVP | 로그인 엔드포인트 | src/api/auth.rs:88 | ✅ |
| G-SFR-AUTH-003 | Core | 토큰 갱신 | ⚠️ 미구현 | 🔴 |
| G-SER-API-002 | Core | 속도 제한 | ⚠️ 미구현 | 🔴 |

### 구현 파일
| 파일 | 요구사항 | 줄 |
|------|---------|-----|
| src/auth/login.rs | G-SFR-AUTH-001 | 42 |
| src/auth/hash.rs | G-SFR-AUTH-002 | 15 |
| src/api/auth.rs | G-SFR-AUTH-API-001 | 88 |
```

### 2. 코드 기반 매핑

코드 파일이 구현하는 요구사항 표시:

```bash
gido analyze mapping --code src/auth/login.rs
```

**출력:**
```markdown
## 매핑: src/auth/login.rs

### 구현한 요구사항

| ID | 티어 | 요구사항 |
|----|------|---------|
| G-SFR-AUTH-001 | MVP | WHEN 사용자가 유효한 자격증명을 제출하면 시스템은 JWT 토큰을 발급해야 한다 (MUST) |

### 구현 상세
- 함수: `login()`
- 줄: 42-67
- 테스트: tests/auth_test.rs:55
- 커버리지: 100%
```

### 3. 요구사항 기반 매핑

특정 요구사항이 구현된 위치 찾기:

```bash
gido analyze mapping --requirement G-SFR-AUTH-001
```

**출력:**
```markdown
## 매핑: G-SFR-AUTH-001

### 요구사항
**G-SFR-AUTH-001** (MVP)
WHEN 사용자가 유효한 자격증명을 제출하면
시스템은 JWT 토큰을 발급해야 한다 (MUST)

### 구현
- **파일**: src/auth/login.rs
- **함수**: `login()`
- **줄**: 42-67
- **테스트**: tests/auth_test.rs:55

### 관련 코드
- src/auth/token.rs - 토큰 생성
- src/middleware/auth.rs - 토큰 검증
- src/api/auth.rs - 로그인 엔드포인트
```

### 모든 매핑

```bash
gido analyze mapping
```

프로젝트의 모든 스펙-코드 매핑을 표시합니다.

## 매핑 상태

| 상태 | 아이콘 | 의미 | 조치 |
|------|------|------|------|
| **구현됨** | ✅ | 코드 존재 및 매핑됨 | 없음 |
| **찾을 수 없음** | 🔴 | 구현을 찾을 수 없음 | 구현 |
| **부분** | ⚠️ | 부분적으로 구현됨 | 완료 |
| **추가** | 🔵 | 스펙에 없는 코드 | 스펙에 추가 또는 제거 |

## 매핑 데이터 구조

```json
{
  "spec": "user-auth",
  "requirement_id": "G-SFR-AUTH-001",
  "tier": "mvp",
  "implementations": [
    {
      "file": "src/auth/login.rs",
      "function": "login",
      "line_start": 42,
      "line_end": 67,
      "test_file": "tests/auth_test.rs",
      "test_line": 55,
      "coverage": 100
    }
  ]
}
```

## 사용 예시

### 모든 미구현 요구사항 찾기

```bash
# 구현되지 않은 모든 요구사항 찾기
gido analyze mapping | grep "미구현"
```

### 매핑 보고서 내보내기

```bash
gido analyze mapping --output mapping-report.md
```

포괄적인 매핑 문서를 생성합니다.

### 패턴으로 검색

```bash
# 인증 관련 모든 매핑 찾기
gido analyze mapping --spec auth
```

"auth"가 포함된 스펙 이름을 퍼지 매칭합니다.

## 매핑 소스

매핑은 다음에서 생성됩니다:

1. **코드 주석**
```rust
// G-SFR-AUTH-001: 사용자 로그인
pub fn login(email: &str, password: &str) -> Result<Token> {
```

2. **테스트 참조**
```rust
#[test]
fn test_g_sfr_auth_001_login() {
    // G-SFR-AUTH-001용 테스트
}
```

3. **구성 파일**
`.gido/mappings/{spec}.json`

4. **자동 감지**
함수 이름, 테스트 이름, 파일 이름의 자동 분석.

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:analyze:gap` | 구현 갭 찾기 |
| `/gido:analyze:sync` | 동기화 상태 확인 |
| `/gido:code:create` | 누락된 요구사항 구현 |
| `/gido:code:review` | 매핑된 코드 리뷰 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:analyze:mapping"] --> B{발견?}
    B -->|예| C[코드 보기]
    B -->|아니오| D["/gido:code:create"]
    C --> E[검증]
    D --> E
```

## 팁

- **특정 쿼리 사용**: 정확도를 위해 스펙, 코드, 또는 요구사항으로 필터링
- **커버리지 확인**: 매핑은 각 요구사항의 테스트 커버리지를 표시
- **매핑 업데이트**: 매핑을 새로고치려면 코드 변경 후 실행
- **공개 API 문서화**: 매핑은 코드 구조 이해에 도움
- **리팩토링 가이드**: 리팩토링 전 매핑 확인

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "매핑을 찾을 수 없음" | 코드에 스펙 주석 추가 또는 매핑 생성기 실행 |
| "여러 매핑" | 하나의 기본 구현만 있는지 확인 |
| "오래된 매핑" | 코드 변경 후 매핑 업데이트 실행 |
| "요구사항을 찾을 수 없음" | 요구사항 ID 형식 확인 (G-XXX-YYY-ZZZ) |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | 매핑 발견 | 결과 검토 |
| 1 | 스펙을 찾을 수 없음 | 스펙 이름 확인 |
| 2 | 코드를 찾을 수 없음 | 파일 경로 확인 |
| 3 | 요구사항을 찾을 수 없음 | 요구사항 ID 확인 |

## 매핑 모범 사례

### 1. 코드 주석

코드에 요구사항 참조 추가:

```rust
// G-SFR-AUTH-001: JWT 토큰 사용자 로그인
pub fn login(email: &str, password: &str) -> Result<Token> {
    // 구현
}
```

### 2. 테스트 명명

요구사항 후에 테스트 이름 지정:

```rust
#[test]
fn test_g_sfr_auth_001_login_with_valid_credentials_returns_token() {
    // G-SFR-AUTH-001용 테스트
}
```

### 3. 일관된 ID

정확한 요구사항 ID 사용:
- ✅ G-SFR-AUTH-001
- ❌ G-SFR-AUTH1
- ❌ auth-001

### 4. 파일 조직

요구사항별로 코드 조직:

```
src/
├── auth/
│   ├── login.rs      # G-SFR-AUTH-001
│   ├── token.rs      # G-SFR-AUTH-003
│   └── hash.rs       # G-SFR-AUTH-002
└── api/
    └── auth.rs       # G-SFR-API-001
```

## 매핑 형식

### 텍스트 형식 (기본값)

사람이 읽기 쉬운 테이블 형식.

### JSON 형식

자동화를 위한 기계 판독 가능 형식:

```bash
gido analyze mapping --spec user-auth --format json --output mapping.json
```

### 마크다운 형식

문서 친화적:

```bash
gido analyze mapping --output MAPPING.md
```

## 매핑 커버리지

매핑 커버리지 추적:

```markdown
## 매핑 커버리지

| 스펙 | 요구사항 | 매핑됨 | 커버리지 |
|------|---------|--------|----------|
| user-auth | 5 | 5 | 100% |
| payment | 8 | 6 | 75% |
| cart | 4 | 2 | 50% |
| **전체** | **17** | **13** | **76%** |

**목표**: 100% 매핑
```
