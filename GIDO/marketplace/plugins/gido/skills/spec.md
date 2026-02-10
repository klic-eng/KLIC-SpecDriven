---
name: gido:spec
description: 스펙 작성
cli_command: gido spec new <name>
category: spec
arguments:
  - name: name
    description: Feature/project name
    required: true
    type: string
  - name: --template
    description: Use specific template (api, ui, backend, etc.)
    required: false
    type: string
  - name: --strict
    description: Strict validation mode
    required: false
    type: boolean
  - name: --chobo
    description: Non-developer PDCA mode
    required: false
    type: boolean
examples:
  - command: gido spec new user-auth
    description: Create new user authentication spec
  - command: gido spec new api-gateway --template api
    description: Create API spec using template
related:
  - gido:check:spec
  - gido:project:init
  - gido:project:plan
workflows:
  - name: "Spec Writing Workflow"
    steps:
      - gido:project:init
      - gido:spec
      - gido:check:spec
      - gido:project:plan
---

# /gido:spec - Spec (기도) Writing

## Overview

Write spec requirements using EARS (Easy Approach to Requirements Syntax) + RFC 2119 notation. This is the core documentation for all feature development.

**Core principle**: Clear requirements = less rework.

> **기도(祈禱)** = Spec/Requirements Document

## When to Use

**Use when:**
- Writing new feature requirements
- Adding requirements to existing spec
- Converting user stories to formal specs
- Documenting API contracts

**Don't use when:**
- Starting a new feature from scratch (use `/gido:project:init` first)
- Non-technical planning (use `/gido:chobo new`)
- Just need to validate existing spec (use `/gido:check:spec`)

## CLI Command

```bash
gido spec new <name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `name` | string | Yes | Feature/project name (kebab-case) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--template` | string | Template type (api, ui, backend) | default |
| `--strict` | flag | Treat warnings as errors | false |
| `--chobo` | flag | Non-developer PDCA mode | false |

## EARS + RFC 2119 Format

### Basic Syntax

```markdown
WHEN [condition/event]
THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)
```

### Requirement Keywords

| Keyword | Meaning | Exceptions Allowed |
|----------|---------|-------------------|
| `MUST` / `SHALL` | Absolute requirement | No |
| `SHOULD` | Strongly recommended | Yes, with rationale |
| `MAY` | Optional | Yes |

### 요구사항 예시

```markdown
### [G-SFR-AUTH-001] ✅ MVP: 사용자 로그인
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 발급해야 한다 (MUST)

### [G-SFR-AUTH-002] ✅ MVP: 비밀번호 검증
WHEN 사용자가 8자 미만의 비밀번호를 생성하면
THE SYSTEM SHALL 오류 메시지와 함께 거부해야 한다 (MUST)

### [G-SFR-AUTH-003] 🔵 Core: 로그인 유지
WHEN 사용자가 "로그인 유지" 옵션을 선택하면
THE SYSTEM SHOULD 장기 lived 토큰을 발급해야 한다 (SHOULD)
```

## 티어 시스템

| 아이콘 | 티어 | 의미 | 우선순위 |
|------|------|---------|----------|
| ✅ | MVP | 최소 실행 가능 기능 | 1순위 (반드시 구현) |
| 🔵 | Core | 핵심 기능 | 2순위 (첫 번째 릴리스) |
| 🟡 | Product | 제품 향상 | 3순위 (향후 릴리스) |
| 🔴 | RFP | 제안 수준 | 4순위 (향후 고려) |

## 카테고리 접두사

### 1. 기능 및 아키텍처 (Functional & Architecture)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|---------|
| `G-SFR` | 기능 요구사항 | 시스템이 수행해야 할 구체적 기능 | G-SFR-AUTH-001 |
| `G-ECR` | 시스템/배포 | H/W, S/W 구성 및 도입 내역 | G-ECR-INFRA-001 |
| `G-DAR` | 데이터 요구사항 | DB 설계 및 데이터 이관 | G-DAR-USER-001 |
| `G-SIR` | 인터페이스 | 내·외부 연계 및 UI 편의성 | G-SIR-API-001 |

### 2. 비기능 및 품질 (Non-Functional & Quality)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|---------|
| `G-PER` | 성능 | 처리 속도, 응답 시간, 가용성 | G-PER-API-001 |
| `G-SER` | 보안 | 기밀성, 암호화, 접근 통제 | G-SER-AUTH-001 |
| `G-QUR` | 품질 | 신뢰성, 호환성, 유지보수성 | G-QUR-REL-001 |
| `G-STR` | 표준 | 법령, 웹 표준, 프레임워크 준수 | G-STR-WEB-001 |
| `G-COR` | 제약조건 | 기술적 제약, 지식재산권 등 | G-COR-LIC-001 |

### 3. 관리 및 지원 (Management & Operation)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|---------|
| `G-TER` | 테스트 | 단계별 테스트 계획 및 수행 | G-TER-AUTH-001 |
| `G-PMR` | 관리 | 일정, 인력, 위험 관리 | G-PMR-SCHED-001 |
| `G-PSR` | 지원 | 교육, 기술이전, 하자보수 | G-PSR-EDU-001 |

## Usage Examples

### Basic Spec Creation

```bash
gido spec new user-auth
```

Opens editor with EARS template:
```markdown
---
spec_id: "user-auth"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

# User Authentication Requirements

## Overview
- **Purpose**: Enable users to authenticate with email/password
- **Scope**: Login, logout, password reset

## Functional Requirements

### [G-SFR-AUTH-001] User Login
WHEN user submits valid email and password
THE SYSTEM SHALL authenticate and issue JWT token (MUST)

### [G-SFR-AUTH-002] Invalid Credentials
WHEN user submits invalid credentials
THE SYSTEM SHALL return 401 with error message (MUST)

## Non-Functional Requirements
- Response time < 200ms (P95)
- JWT expires in 24 hours
```

### Using Templates

```bash
# API Backend spec
gido spec new payment-api --template api

# UI Component spec
gido spec new dashboard --template ui

# CLI tool spec
gido spec new data-cli --template cli-cicd
```

### Strict Validation

```bash
gido spec new user-auth --strict
```

Treats all EARS/RFC violations as errors (not warnings).

## Available Templates

Reference existing specs in `.gido/templates/`:

```
.gido/templates/
├── cli-cicd/           # CLI/CI-CD integration
├── docs-site/          # Documentation site
├── export-html-ui/     # HTML export UI
├── spec-workflow/      # Spec workflow tools
└── README.md           # Template guide
```

## Spec File Structure

```
.gido/specs/{name}/
├── requirements.md   # EARS + RFC 2119 requirements (REQUIRED)
├── design.md         # Technical design (OPTIONAL)
├── tasks.md          # Implementation tasks (AUTO-GENERATED)
└── metadata.json     # Spec metadata (AUTO-GENERATED)
```

## Constitution Compliance

When writing specs, follow these rules:

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-SPEC-001** | 치명적 | requirements.md에 있는 기능만 구현 |
| **K-SPEC-002** | 높음 | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-003** | 높음 | 범위를 목표 티어로 제한 |
| **K-SPEC-004** | 치명적 | 헌법 준수 요구사항 포함 |
| **K-SEC-001** | 치명적 | 요구사항에 하드코딩된 시크릿 없음 |

## Validation

After writing specs, validate with:

```bash
# Check format
gido check spec user-auth

# Check against code
gido analyze gap user-auth
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:spec` | Validate spec format |
| `/gido:analyze:gap` | Check spec vs code gap |
| `/gido:project:plan` | Create implementation plan |
| `/gido:code:create` | Generate code from spec |

## Workflow Context

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:check:spec"]
    C --> D["/gido:project:plan"]
    D --> E["/gido:code:create"]
```

## Tips

- **Be Specific**: Vague requirements = implementation debates
- **Use Tiers**: Not everything needs to be MVP
- **Reference Templates**: Don't start from scratch
- **Validate Early**: Catch EARS issues before implementation

## Troubleshooting

| 이슈 | 해결책 |
|-------|----------|
| "잘못된 EARS 형식" | 확인: `WHEN ... THE SYSTEM SHALL ...` 문법 |
| "RFC 2119 키워드 누락" | SHALL 뒤에 MUST/SHOULD/MAY 추가 |
| "티어 불일치" | 티어 아이콘이 우선순위와 일치하는지 확인 |
| "템플릿을 찾을 수 없음" | `.gido/templates/{name}/` 존재 확인 |
