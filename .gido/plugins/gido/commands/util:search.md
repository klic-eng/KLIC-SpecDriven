---
name: 기도:유틸:검색
description: 키워드, ID 또는 태그로 스펙, 요구사항 또는 코드를 검색할 때 사용
cli_command: gido util search <query> [options]
category: util
arguments:
  - name: query
    description: 검색 쿼리 (키워드, 요구사항 ID 또는 태그)
    required: true
    type: string
  - name: --in
    description: 검색 대상 (spec, code, all)
    required: false
    type: string
  - name: --type
    description: 검색 유형 (keyword, id, tag, regex)
    required: false
    type: string
  - name: --tier
    description: 티어로 필터링 (mvp, core, product, rfp)
    required: false
    type: string
  - name: --category
    description: 요구사항 카테고리로 필터링 (SFR, DAR, SER, PER, TER)
    required: false
    type: string
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido util search "authentication" --in spec
    description: 인증 키워드로 스펙 검색
  - command: gido util search "G-SFR-AUTH-001" --type id
    description: ID로 특정 요구사항 찾기
  - command: gido util search "security" --type tag --tier mvp
    description: MVP 보안 요구사항 검색
related:
  - gido:util:list
  - gido:spec
  - gido:analyze:mapping
workflows:
  - name: "검색 워크플로우"
    steps:
      - gido:util:search
      - 결과 검토
      - 스펙 또는 코드로 이동
      - 편집 또는 구현
---

# /gido:util:search - 스펙 및 코드 검색

## 개요

키워드, 요구사항 ID 또는 태그로 스펙, 요구사항 및 코드를 검색합니다. 기능이 명시되거나 구현된 위치를 빠르게 찾습니다.

**핵심 원칙**: 무엇이든 즉시 찾습니다. 검색은 기본 탐색 방법입니다.

## 사용 시점

**다음 경우에 사용:**
- 특정 요구사항 찾기 시
- 기능이 구현된 위치 찾기 시
- 모든 스펙에서 키워드 검색 시
- 태그 또는 카테고리로 요구사항 찾기 시
- 스펙과 코드 교차 참조 시

**다음 경우에는 사용하지 않음:**
- 모든 스펙 검색 (대신 `/gido:util:list specs` 사용)
- 특정 스펙 보기 (대신 `/gido:spec` 사용)
- 구현 상태 확인 (대신 `/gido:analyze:mapping` 사용)

## CLI 명령어

```bash
gido util search <query> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `query` | string | 예 | 검색어 (키워드, ID 또는 태그) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--in` | string | 검색 대상: spec, code, all | all |
| `--type` | string | 검색 유형: keyword, id, tag, regex | keyword |
| `--tier` | string | 티어로 필터: mvp, core, product, rfp | 모든 티어 |
| `--category` | string | 카테고리로 필터: SFR, DAR, SER, PER, TER | 모든 카테고리 |
| `--format` | string | 출력: text, json, markdown | text |
| `--case-sensitive` | flag | 대소문자 구분 검색 | false |
| `--exact` | flag | 정확히 일치만 | false |

## 검색 유형

### 1. 키워드 검색 (기본값)

요구사항 설명에서 텍스트 검색:

```bash
gido util search "authentication"
```

**출력:**
```markdown
## Search Results: "authentication"

### Requirements Found: 8

| ID | Tier | Category | Requirement | Spec |
|----|------|----------|-------------|------|
| G-SFR-AUTH-001 | MVP | SFR | WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST) | user-auth |
| G-SFR-AUTH-002 | MVP | SFR | WHEN password provided THE SYSTEM SHALL hash with Argon2id (MUST) | user-auth |
| G-SER-AUTH-001 | MVP | SER | THE SYSTEM SHALL use JWT tokens (MUST) | user-auth |

### Code Implementations: 5
| File | Lines | Requirement |
|------|-------|-------------|
| src/auth/login.rs | 42-67 | G-SFR-AUTH-001 |
| src/auth/hash.rs | 15-30 | G-SFR-AUTH-002 |
| src/api/auth.rs | 88-120 | G-SER-AUTH-001 |

### Total Results: 13
```

### 2. ID 검색

ID로 특정 요구사항 찾기:

```bash
gido util search "G-SFR-AUTH-001" --type id
```

**출력:**
```markdown
## Requirement: G-SFR-AUTH-001

### Specification
**Tier**: MVP
**Category**: G-SFR (Functional Requirement)
**Priority**: MUST

**EARS Format**:
WHEN user submits valid credentials
THE SYSTEM SHALL authenticate and return JWT token (MUST)

### Implementation
- **File**: src/auth/login.rs
- **Function**: `login()`
- **Lines**: 42-67
- **Test**: tests/auth_test.rs:55

### Traceability
✅ Spec → Code mapped
✅ Test exists
✅ Coverage: 100%
```

### 3. 태그 검색

사용자 정의 태그로 검색:

```bash
gido util search "security" --type tag
```

`security`로 태그된 모든 요구사항을 찾습니다.

### 4. 정규식 검색

고급 패턴 일치:

```bash
gido util search "G-(SFR|DAR)-.*" --type regex
```

모든 기능 및 데이터 요구사항을 검색합니다.

## 필터

### 티어 필터

특정 티어만 검색:

```bash
gido util search "authentication" --tier mvp
```

### 카테고리 필터

요구사항 카테고리로 검색:

| 카테고리 | 설명 |
|----------|-------------|
| **G-SFR** | 기능 요구사항 |
| **G-DAR** | 데이터 요구사항 |
| **G-SER** | 보안 요구사항 |
| **G-PER** | 성능 요구사항 |
| **G-TER** | 테스트 요구사항 |

```bash
gido util search "api" --category SFR
```

## 검색 대상

### 스펙 검색 (`--in spec`)

다음에서 검색:
- `.gido/specs/*/requirements.md`
- `.gido/specs/*/design.md`
- `.gido/specs/*/acceptance.md`

### 코드 검색 (`--in code`)

다음에서 검색:
- 소스 파일 (`.rs`, `.ts`, `.tsx`, `.py` 등)
- 테스트 파일
- 요구사항 참조가 있는 주석

### 전체 검색 (`--in all`)

스펙과 코드 모두 검색 (기본값).

## 사용 예시

### 빠른 기능 조회

```bash
gido util search "password reset"
```

비밀번호 재설정이 명시되고 구현된 위치 찾기.

### 모든 MVP 요구사항 찾기

```bash
gido util search "*" --tier mvp --type id
```

모든 MVP 요구사항 ID 나열.

### 구현되지 않은 요구사항 찾기

```bash
gido util search "G-SFR-*" --type regex | grep "Not found"
```

### 교차 참조

```bash
# 요구사항 찾기
gido util search "G-SFR-AUTH-001" --type id

# 구현 찾기
gido util search "G-SFR-AUTH-001" --in code
```

## 검색 구문

### 와일드카드

| 패턴 | 일치 |
|---------|---------|
| `*` | 모든 문자 |
| `?` | 단일 문자 |
| `[abc]` | 세트의 모든 문자 |
| `[!abc]` | 세트에 없는 문자 |

```bash
gido util search "G-SFR-AUTH-???" --type id
```

### 부울 연산자

| 연산자 | 설명 |
|----------|-------------|
| `AND` | 두 용어 모두 |
| `OR` | 어느 한 용어 |
| `NOT` | 용어 제외 |

```bash
gido util search "authentication AND password"
gido util search "login OR signup"
gido util search "api NOT graphql"
```

### 구문 검색

```bash
gido util search '"user authentication"'
```

정확한 구문 일치.

## 출력 형식

### 텍스트 형식 (기본값)

사람이 읽기 쉬운 테이블 형식.

### JSON 형식

```bash
gido util search "auth" --format json
```

**출력:**
```json
{
  "query": "auth",
  "results": [
    {
      "id": "G-SFR-AUTH-001",
      "tier": "mvp",
      "requirement": "WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)",
      "spec": "user-auth",
      "implementation": {
        "file": "src/auth/login.rs",
        "lines": "42-67"
      }
    }
  ],
  "total": 13
}
```

### Markdown 형식

```bash
gido util search "auth" --format markdown --output search-results.md
```

문서화 준비된 출력 생성.

## 검색 성능

| 범위 | 파일 | 일반적인 시간 |
|-------|-------|--------------|
| 단일 스펙 | 1 | < 10ms |
| 모든 스펙 | 10-50 | < 100ms |
| 모든 코드 | 100-500 | < 500ms |
| 전체 (스펙 + 코드) | 500+ | < 1s |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:util:list` | 모든 스펙, 도구, 도메인 목록 |
| `/gido:spec` | 특정 스펙 보기/편집 |
| `/gido:analyze:mapping` | 스펙-코드 매핑 보기 |
| `/gido:analyze:gap` | 구현 갭 확인 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A[Need to find something] --> B["/gido:util:search"]
    B --> C{Results?}
    C -->|Yes| D[View Spec/Code]
    C -->|No| E[Try different query]
    D --> F[Edit/Implement]
    E --> B
```

## 팁

- **넓게 시작하라**: 먼저 단일 키워드를 사용한 다음 세분화
- **ID 사용**: 정확한 ID 검색이 가장 빠름
- **조기 필터링**: 결과를 줄이기 위해 `--tier`와 `--category` 사용
- **쿼리 저장**: 문서화를 위해 `--format json --output results.json` 사용
- **필터 결합**: 정밀한 결과를 위해 `--tier mvp --category SFR`

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "No results found" | 더 넓은 쿼리나 다른 `--type` 시도 |
| "Too many results" | 필터 추가 (`--tier`, `--category`) |
| "ID not found" | ID 형식 확인 (G-XXX-YYY-ZZZ) |
| "Search slow" | `--in spec`으로 범위 축소 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 결과 발견 | 출력 검토 |
| 1 | 결과 없음 | 다른 쿼리 시도 |
| 2 | 잘못된 검색 유형 | keyword, id, tag 또는 regex 사용 |
| 3 | 필터 오류 | tier/category 값 확인 |

## 검색 모범 사례

### 1. 일관된 ID 사용

```
✅ G-SFR-AUTH-001
❌ auth-001
❌ AUTH001
```

### 2. 요구사항 태그 지정

```markdown
<!-- requirements.md -->
<!-- @tag:security @tag:mvp -->
✅ **[G-SFR-AUTH-001]** MVP
WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)
```

### 3. 코드에서 참조

```rust
// G-SFR-AUTH-001: User authentication
pub fn login(email: &str, password: &str) -> Result<Token> {
```

### 4. 검색 워크플로우

```bash
# 1. 요구사항 찾기
gido util search "authentication" --tier mvp

# 2. 전체 요구사항 보기
gido util search "G-SFR-AUTH-001" --type id

# 3. 구현 찾기
gido util search "G-SFR-AUTH-001" --in code

# 4. 매핑 확인
gido analyze mapping --requirement G-SFR-AUTH-001
```
