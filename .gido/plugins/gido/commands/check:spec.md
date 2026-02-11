---
name: gido:check:spec
description: 스펙 형식 검증, EARS + RFC 2119 준수 및 완전성 확인 시 사용
cli_command: gido check spec [name]
category: check
arguments:
  - name: name
    description: 검증할 스펙 이름
    required: false
    type: string
  - name: --strict
    description: 경고를 에러로 처리
    required: false
    type: boolean
  - name: --fix
    description: 일반적인 문제 자동 수정
    required: false
    type: boolean
examples:
  - command: gido check spec user-auth
    description: user-auth 스펙 형식 검증
  - command: gido check spec --strict
    description: 모든 스펙을 엄격 모드로 검증
related:
  - gido:spec
  - gido:code:create
  - gido:project:plan
workflows:
  - name: "스펙 검증 워크플로우"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:check:spec - 스펙 형식 검증

## 개요

EARS + RFC 2119 형식 준수, 완전성, 명확성에 대해 스펙 파일을 검증합니다. 구현 전에 일반적인 문제를 사전에 발견합니다.

**핵심 원칙**: 코드 작성 전에 스펙 문제를 수정하세요.

## 사용 시점

**다음 경우에 사용:**
- 스펙 요구사항을 작성하거나 편집한 후
- 구현을 시작하기 전
- 기존 스펙을 수정한 후
- CI/CD 파이프라인에서 품질 게이트로 사용할 때

**다음 경우에는 사용하지 마세요:**
- 단순히 스펙을 볼 때 (대신 `/gido:util:list specs` 사용)
- 비기술적 검토 (대신 `/gido:spec-check` 사용)

## CLI 명령어

```bash
gido check spec [name] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `name` | string | 아니오 | 스펙 이름 (생략 시 전체 검증) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--strict` | flag | 경고를 에러로 처리 | false |
| `--fix` | flag | 일반적인 문제 자동 수정 | false |

## 검증 항목

### 1. EARS 형식 준수

**필수 패턴:**
```markdown
WHEN [조건/이벤트]
THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)
```

**검사 항목:**
- ✅ `WHEN` 절 존재
- ✅ `THE SYSTEM SHALL/MUST/SHOULD/MAY` 존재
- ✅ 괄호 안 키워드 포함
- ❌ 조건 누락
- ❌ 키워드 누락
- ❌ 잘못된 문법 (`SYSTEM MUST` → `THE SYSTEM SHALL MUST`)

### 2. RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 |
|----------|---------|-------------------|
| `MUST` / `SHALL` | 절대적 요구사항 | 아니오 |
| `SHOULD` | 강력하게 권장 | 예, 사유 포함 |
| `MAY` | 선택사항 | 예 |

**검사 항목:**
- ✅ `SHALL` 다음에 키워드 존재
- ✅ 일관된 사용 (같은 요구사항에서 `MUST`/`SHALL` 혼용 금지)
- ❌ 키워드 누락
- ❌ 잘못된 키워드 (`CAN`, `WILL`은 유효하지 않음)

### 3. 요구사항 ID 형식

**필수 패턴:**
```markdown
[G-{CATEGORY}-{SUBCATEGORY}-{NNN}]
```

**카테고리:**
- `SFR`: 기능 요구사항 (Functional Requirements)
- `DAR`: 데이터 요구사항 (Data Requirements)
- `SER`: 서비스/보안 (Service/Security)
- `PER`: 성능 (Performance)
- `TER`: 테스트 요구사항 (Test Requirements)
- `COR`: 헌법/준수 (Constitution/Compliance)

**검사 항목:**
- ✅ 고유한 ID
- ✅ 순차적 번호 매기기
- ❌ 중복 ID
- ❌ 잘못된 형식

### 4. 티어 시스템

| 아이콘 | 티어 | 의미 |
|------|------|---------|
| ✅ | MVP | 최소 실행 가능, 반드시 구현 |
| 🔵 | Core | 핵심 기능, 첫 번째 릴리스 |
| 🟡 | Product | 제품 향상, 향후 계획 |
| 🔴 | RFP | 제안 수준, 향후 고려 대상 |

**검사 항목:**
- ✅ 티어 아이콘 존재
- ✅ 최소 하나의 MVP (✅) 요구사항
- ❌ 모든 요구사항이 RFP (🔴)인 경우

### 5. 완전성

**필수 섹션:**
- [x] 개요 (목적, 범위)
- [x] 기능 요구사항 (최소 1개 MVP)
- [x] 메타데이터 (spec_id, version, tier, status)

**선택적 섹션:**
- 비기능 요구사항
- 제약사항
- 설계 문서

### 6. 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **G-COR-CONST-001** | CRITICAL | 헌법 준수 요구사항 포함 |
| **G-SER-AI-001** | CRITICAL | AI 생성 콘텐츠 라벨링 (해당 시) |
| **G-SER-PII-001** | CRITICAL | PII 경고 (외부 데이터 사용 시) |

## 사용 예시

### 단일 스펙 검증

```bash
gido check spec user-auth
```

**출력:**
```markdown
## 스펙 검증: user-auth

### 형식 검사
✅ EARS 문법: 8/8 유효
✅ RFC 2119: 8/8 유효
✅ 요구사항 ID: 8/8 고유
✅ 티어 분포: 5 MVP, 2 Core, 1 Product

### 완전성
✅ 개요 섹션: 완료
✅ 기능 요구사항: 8 (5 MUST, 2 SHOULD, 1 MAY)
⚠️ 비기능 요구사항: 누락 (권장)

### 헌법 준수
✅ G-COR-CONST-001: 포함됨

### 전체: ✅ 통과 (2개 경고)
```

### 엄격 모드

```bash
gido check spec user-auth --strict
```

모든 경고를 에러로 처리합니다. CI/CD 파이프라인에서 사용하세요.

### 자동 수정

```bash
gido check spec user-auth --fix
```

일반적인 문제를 자동으로 수정합니다:
- `SYSTEM SHALL` 앞에 누락된 `THE`
- 누락된 괄호 키워드
- 표준 포맷팅

### 전체 스펙 검증

```bash
gido check spec
```

`.gido/specs/`의 모든 스펙을 검증합니다.

## 검증 결과

### 통과 조건

모든 필수 검사 통과:
```
✅ EARS 형식 준수
✅ RFC 2119 키워드 사용
✅ 요구사항 ID 고유성
✅ 티어 분포 (최소 1개 MVP)
✅ 완전성 (개요 + 요구사항)
✅ 헌법 준수
```

### 실패 조건

치명적 검사 실패:
```
❌ EARS 형식: 3개 오류
❌ RFC 2119: 2개 오류
❌ 요구사항 ID: 1개 중복
❌ 완전성: 개요 누락
```

### 에러 카테고리

| 카테고리 | 아이콘 | 구현 차단? |
|----------|------|-------------------------|
| CRITICAL | 🔴 | 예 |
| HIGH | 🟠 | 예 |
| MEDIUM | 🟡 | 경고만 |
| LOW | 🔵 | 정보만 |

## 일반적인 문제 및 수정 방법

### EARS 형식 문제

| 문제 | 예시 | 수정 |
|-------|---------|-----|
| `WHEN` 누락 | `SYSTEM SHALL login` | 추가: `WHEN user requests login THE SYSTEM SHALL login` |
| 키워드 누락 | `THE SYSTEM SHALL respond` | 추가: `(MUST/SHOULD/MAY)` |
| 잘못된 주어 | `USER SHALL login` | 변경: `THE SYSTEM SHALL enable user login` |

### RFC 2119 문제

| 문제 | 예시 | 수정 |
|-------|---------|-----|
| 잘못된 키워드 | `SYSTEM CAN login` | 사용: `SYSTEM MAY login` |
| 키워드 누락 | `THE SYSTEM SHALL` | 추가: `(MUST/SHOULD/MAY)` |
| 불일치 사용 | `MUST`/`SHALL` 혼용 | 일관된 키워드 사용 |

### ID 문제

| 문제 | 예시 | 수정 |
|-------|---------|-----|
| 중복 ID | 두 개 `G-SFR-001` | 두 번째를 `G-SFR-002`로 재번호 매기기 |
| 잘못된 형식 | `SFR-001` (G- 누락) | 사용: `G-SFR-001` |
| 비순차적 | `001`, `003`, `005` | 재번호: `001`, `002`, `003` |

## 헌법 준수

검증 시 다음 규칙이 포함되어 있는지 확인하세요:

| 규칙 | 심각도 | 검사 |
|------|----------|-------|
| **K-SPEC-001** | CRITICAL | 요구사항이 EARS + RFC 2119 사용 |
| **K-SPEC-002** | HIGH | 명확한 수용 기준 |
| **K-SPEC-003** | HIGH | 범위가 목표 티어로 제한됨 |
| **K-SPEC-004** | CRITICAL | 헌법 준수 포함됨 |
| **K-SEC-001** | CRITICAL | 요구사항에 하드코딩된 시크릿 없음 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:spec` | 스펙 요구사항 작성/편집 |
| `/gido:code:create` | 검증된 스펙에서 코드 생성 |
| `/gido:project:plan` | 구현 계획 생성 |
| `/gido:analyze:gap` | 스펙 vs 코드 갭 확인 |
| `/gido:code:fix` | 스펙 문제 자동 수정 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:check:spec"]
    B -->|통과| C["/gido:project:plan"]
    B -->|실패| D["문제 수정"]
    D --> B
```

## 팁

- **조기 검증**: 구현 전에 문제를 발견하세요
- **엄격 모드 사용**: CI/CD에서 품질 게이트로 사용
- **자동 수정 우선**: 수동 편집 전 `--fix` 시도
- **티어 확인**: 최소 하나의 MVP (✅) 요구사항 확인
- **경고 검토**: HIGH 이슈는 처리해야 합니다

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "스펙을 찾을 수 없음" | `.gido/specs/{name}/requirements.md` 존재 확인 |
| "파싱 에러" | YAML frontmatter 문법 확인 |
| "EARS 검증 실패" | `WHEN ... THE SYSTEM SHALL ... (MUST)` 형식 검토 |
| "중복 ID 발견" | 요구사항을 순차적으로 재번호 매기기 |
| "MVP 요구사항 없음" | 최소 하나의 ✅ 티어 요구사항 추가 |

## 종료 코드

| 코드 | 의미 |
|------|---------|
| 0 | 모든 검증 통과 |
| 1 | 치명적 에러 발견 |
| 2 | 높은 심각도 이슈 발견 (엄격 모드) |
| 3 | 파일을 찾을 수 없음 또는 파싱 에러 |
