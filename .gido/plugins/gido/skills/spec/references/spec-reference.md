## Edit Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--file` | string | File type to edit (requirements, design, tasks, acceptance, constitution, steering) | requirements |
| `--editor` | string | Editor to use (vi, nano, vim, code) | auto-detect |
| `--validate` | flag | Auto-validate after edit | false |

## Interactive Mode (--interactive)

When using `--interactive`, GIDO guides you through 5 stages:

| Stage | Document | Description |
|-------|----------|-------------|
| 1 | **steering.md** | Product/Tech/Structure 3-axis direction |
| 2 | **requirements.md** | EARS + RFC 2119 requirements |
| 3 | **design.md** | Architecture, components, API, database |
| 4 | **tasks.md** | TDD-based implementation tasks |
| 5 | **acceptance.md** | Gherkin format acceptance criteria |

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

### Interactive Mode

```bash
# Full interactive spec creation with 5 stages
gido spec new user-auth --interactive

# Interactive mode with auto-classification
gido spec new payment-api --interactive --auto-classify
```

**Stage 1 - Steering**: Questions about target users, product goal, tech stack, team structure
**Stage 2 - Requirements**: EARS format requirement entries with tier/priority selection
**Stage 3 - Design**: Architecture pattern, components, data models, API style, database
**Stage 4 - Tasks**: Task list with TDD methodology
**Stage 5 - Acceptance**: Gherkin format (Given-When-Then) test scenarios

### Strict Validation

```bash
gido spec new user-auth --strict
```

Treats all EARS/RFC violations as errors (not warnings).

## Available Editors

The edit command auto-detects available editors in this order:
1. `code` (VS Code) - GUI editor (requires terminal)
2. `nano` - Simple terminal editor
3. `vim` - Advanced terminal editor
4. `vi` - Basic terminal editor

You can override with `--editor` option:
```bash
gido spec edit my-feature --editor vim
```

## Available File Types

| File | Description | Auto-Validated |
|------|-------------|----------------|
| `requirements` | EARS + RFC 2119 requirements (CORE) | ✅ Yes |
| `design` | Technical design & architecture | ❌ No |
| `tasks` | Implementation tasks with TDD | ❌ No |
| `acceptance` | Acceptance criteria | ❌ No |
| `constitution` | Constitution compliance (K-SPEC-004) | ❌ No |
| `steering` | Product/Tech/Structure 3-axis alignment | ❌ No |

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

## Template Variables (템플릿 변수)

Templates use Korean variable names for consistency. When rendering templates, these variables are automatically substituted:

| 변수 (Variable) | 설명 (Description) | 예시 (Example) | 사용되는 템플릿 |
|-----------------|-------------------|----------------|----------------|
| `{{스펙명}}` | 스펙 식별자 (kebab-case) | `user-auth` | requirements, design, tasks, steering |
| `{{기능명}}` | 기능 표시 이름 (Title Case) | `User Authentication` | requirements, design, tasks, steering |
| `{{날짜}}` | 생성 날짜 (YYYY-MM-DD) | `2026-02-11` | requirements, design, tasks, steering, acceptance |
| `{{프로젝트명}}` | 프로젝트 식별자 | `my-project` | constitution |
| `{{완료일}}` | 완료 날짜 | `2026-03-01` | report (chobo) |
| `{{작성자}}` | 작성자 이름 | `홍길동` | report (chobo) |
| `{{스펙_아이디}}` | 스펙 아이디 | `user-auth` | acceptance |

### Variable Naming Convention

```yaml
# Template YAML frontmatter
---
template: gido/requirements
version: 2.0.0
variables:
  - 스펙명      # Korean variable names
  - 날짜       # for consistency
  - 기능명
---

# Template body
# {{기능명}} 요구사항

> 스펙: {{스펙명}}
> 작성일: {{날짜}}
```

### GIDO 템플릿 vs Chobo 템플릿

| 템플릿 유형 | 파일 | 주요 변수 |
|------------|------|-----------|
| GIDO | requirements, design, tasks, steering, acceptance | 스펙명, 날짜, 기능명 |
| GIDO | constitution | 프로젝트명, 날짜, 스펙명 |
| Chobo | requirements, design, tasks, acceptance, constitution, report | 스펙명, 날짜, 기능명, 작성자, 완료일 |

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

## Workflow Context

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:check:spec"]
    C --> D["/gido:project:plan"]
    D --> E["/gido:code:create"]
```

