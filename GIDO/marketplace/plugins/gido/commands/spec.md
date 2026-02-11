---
name: 기도:스펙
description: EARS + RFC 2119 표기법으로 스펙 요구사항을 작성하거나 편집할 때 사용
cli_command: gido spec new <name>
category: spec
arguments:
  - name: name
    description: 기능/프로젝트 이름
    required: true
    type: string
  - name: --template
    description: 특정 템플릿 사용 (api, ui, backend 등)
    required: false
    type: string
  - name: --strict
    description: 엄격한 검증 모드
    required: false
    type: boolean
  - name: --chobo
    description: 비개발자 PDCA 모드
    required: false
    type: boolean
examples:
  - command: gido spec new user-auth
    description: 새 사용자 인증 스펙 생성
  - command: gido spec new api-gateway --template api
    description: 템플릿으로 API 스펙 생성
related:
  - gido:check:spec
  - gido:project:init
  - gido:project:plan
workflows:
  - name: "스펙 작성 워크플로우"
    steps:
      - gido:project:init
      - gido:spec
      - gido:check:spec
      - gido:project:plan
---

# /gido:spec - 스펙(기도) 작성

## 개요

EARS (Easy Approach to Requirements Syntax) + RFC 2119 표기법을 사용하여 스펙 요구사항을 작성합니다. 모든 기능 개발을 위한 핵심 문서입니다.

**핵심 원칙**: 명확한 요구사항 = 적은 재작업.

> **기도(祈禱)** = Spec/Requirements Document

## 사용 시기

**다음 경우에 사용:**
- 새 기능 요구사항 작성
- 기존 스펙에 요구사항 추가
- 사용자 스토리를 공식 스펙으로 변환
- API 계약 문서화

**다음 경우에 사용하지 마세요:**
- 처음부터 새 기능 시작 (먼저 `/gido:project:init` 사용)
- 비기술적 계획 (대신 `/gido:chobo new` 사용)
- 기존 스펙 검증만 필요 (대신 `/gido:check:spec` 사용)

## CLI 명령어

```bash
gido spec new <name> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `name` | string | 예 | 기능/프로젝트 이름 (kebab-case) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--template` | string | 템플릿 타입 (api, ui, backend) | default |
| `--strict` | flag | 경고를 오류로 처리 | false |
| `--chobo` | flag | 비개발자 PDCA 모드 | false |

## EARS + RFC 2119 형식

### 기본 구문

```markdown
WHEN [조건/이벤트]
THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)
```

### 요구사항 키워드

| 키워드 | 의미 | 예외 허용 |
|----------|---------|-------------------|
| `MUST` / `SHALL` | 절대 요구사항 | 아니오 |
| `SHOULD` | 강력히 권장 | 예, 근거와 함께 |
| `MAY` | 선택 사항 | 예 |

### 예시 요구사항

```markdown
### [G-SFR-AUTH-001] ✅ MVP: 사용자 로그인
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 발급해야 한다 (MUST)

### [G-SFR-AUTH-002] ✅ MVP: 비밀번호 검증
WHEN 사용자가 8자 미만의 비밀번호를 생성하면
THE SYSTEM SHALL 오류 메시지와 함께 거부해야 한다 (MUST)

### [G-SFR-AUTH-003] 🔵 Core: 로그인 유지
WHEN 사용자가 "로그인 유지" 옵션을 선택하면
THE SYSTEM SHOULD 장기 토큰을 발급해야 한다 (SHOULD)
```

## 티어 시스템

| 아이콘 | 티어 | 의미 | 우선순위 |
|------|------|---------|----------|
| ✅ | MVP | 최소 실행 가능 기능 | 1순위 (반드시 구현) |
| 🔵 | Core | 핵심 기능 | 2순위 (첫 번째 릴리스) |
| 🟡 | Product | 제품 향상 | 3순위 (향후 릴리스) |
| 🔴 | RFP | 제안 수준 | 4순위 (향후 고려) |

## 카테고리 접두사

| 접두사 | 카테고리 | 예시 |
|--------|----------|---------|
| `G-SFR` | 기능 요구사항 | G-SFR-AUTH-001 |
| `G-DAR` | 데이터 요구사항 | G-DAR-USER-001 |
| `G-SER` | 서비스/보안 | G-SER-AUTH-001 |
| `G-PER` | 성능 | G-PER-API-001 |
| `G-TER` | 테스트 요구사항 | G-TER-AUTH-001 |
| `G-COR` | 헌법/준수 | G-COR-CONST-001 |

## 사용 예시

### 기본 스펙 생성

```bash
gido spec new user-auth
```

EARS 템플릿으로 편집기를 열음:
```markdown
---
spec_id: "user-auth"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

# 사용자 인증 요구사항

## 개요
- **목적**: 사용자가 이메일/비밀번호로 인증할 수 있도록 함
- **범위**: 로그인, 로그아웃, 비밀번호 재설정

## 기능 요구사항

### [G-SFR-AUTH-001] 사용자 로그인
WHEN 사용자가 유효한 이메일과 비밀번호를 제출하면
THE SYSTEM SHALL 인증하고 JWT 토큰을 발급해야 한다 (MUST)

### [G-SFR-AUTH-002] 잘못된 자격증명
WHEN 사용자가 잘못된 자격증명을 제출하면
THE SYSTEM SHALL 401과 오류 메시지를 반환해야 한다 (MUST)

## 비기능 요구사항
- 응답 시간 < 200ms (P95)
- JWT는 24시간 후 만료
```

### 템플릿 사용

```bash
# API 백엔드 스펙
gido spec new payment-api --template api

# UI 컴포넌트 스펙
gido spec new dashboard --template ui

# CLI 도구 스펙
gido spec new data-cli --template cli-cicd
```

### 엄격한 검증

```bash
gido spec new user-auth --strict
```

모든 EARS/RFC 위반을 오류로 처리 (경고 아님).

## 사용 가능한 템플릿

`.gido/templates/`의 기존 스펙 참조:

```
.gido/templates/
├── cli-cicd/           # CLI/CI-CD 통합
├── docs-site/          # 문서 사이트
├── export-html-ui/     # HTML 내보내기 UI
├── spec-workflow/      # 스펙 워크플로우 도구
└── README.md           # 템플릿 가이드
```

## 스펙 파일 구조

```
.gido/specs/{name}/
├── requirements.md   # EARS + RFC 2119 요구사항 (필수)
├── design.md         # 기술 설계 (선택)
├── tasks.md          # 구현 작업 (자동 생성)
└── metadata.json     # 스펙 메타데이터 (자동 생성)
```

## 헌법 준수

스펙 작성 시 다음 규칙을 따르세요:

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | requirements.md에 있는 기능만 구현 |
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-003** | HIGH | 범위를 목표 티어로 제한 |
| **K-SPEC-004** | CRITICAL | 헌법 준수 요구사항 포함 |
| **K-SEC-001** | CRITICAL | 요구사항에 하드코딩된 시크릿 금지 |

## 검증

스펙 작성 후 다음으로 검증:

```bash
# 형식 검사
gido check spec user-auth

# 코드와 비교 검사
gido analyze gap user-auth
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:check:spec` | 스펙 형식 검증 |
| `/gido:analyze:gap` | 스펙 vs 코드 갭 검사 |
| `/gido:project:plan` | 구현 계획 생성 |
| `/gido:code:create` | 스펙에서 코드 생성 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:check:spec"]
    C --> D["/gido:project:plan"]
    D --> E["/gido:code:create"]
```

## 팁

- **구체적으로**: 모호한 요구사항 = 구현 논쟁
- **티어 사용**: 모든 것이 MVP일 필요는 없습니다
- **템플릿 참조**: 처음부터 시작하지 마세요
- **조기 검증**: 구현 전 EARS 이슈 발견

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "잘못된 EARS 형식" | 확인: `WHEN ... THE SYSTEM SHALL ...` 구문 |
| "RFC 2119 키워드 누락" | SHALL 뒤에 MUST/SHOULD/MAY 추가 |
| "티어 불일치" | 티어 아이콘이 우선순위와 일치하는지 확인 |
| "템플릿을 찾을 수 없음" | `.gido/templates/{name}/` 존재 확인 |
