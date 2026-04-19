---
name: gido:project:init
description: GIDO 프로젝트 초기화 (.gido/ 생성)
cli_command: gido project init <name>
category: project
arguments:
  - name: name
    description: Feature or project name (e.g., user-auth)
    required: true
    type: string
  - name: --from-legacy
    description: Extract spec from existing codebase
    required: false
    type: boolean
options:
  - name: --from-legacy
    description: Extract spec from existing codebase
    type: boolean
    default: false
  - name: --template
    description: Template preset (default, minimal, full)
    type: string
    default: default
  - name: --tier
    description: Initial target tier (mvp, core, product, rfp)
    type: string
    default: mvp
  - name: --force
    description: Force re-initialization even if spec exists
    type: boolean
    default: false
examples:
  - command: gido project init user-auth
    description: Create new spec structure for user authentication
  - command: gido project init payment-system --from-legacy
    description: Extract spec from existing payment code
related:
  - gido:spec
  - gido:chobo new
workflows:
  - name: "New Feature Development"
    steps:
      - gido:project:init
      - gido:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:project:init - Project/Feature Entry Point

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-INIT-001]** MVP
WHEN 사용자가 `gido project init <name>` 커맨드를 실행하면,
시스템은 `.gido/specs/{name}/` 디렉토리와 하위 템플릿 파일(requirements.md, design.md, tasks.md, metadata.json)을 **MUST** 생성한다.

🟢 **[G-SFR-INIT-002]** MVP
WHEN `<name>` 인자가 kebab-case 형식이 아닌 경우(예: `userAuth`, `User_Auth`),
시스템은 초기화를 거부하고 올바른 형식을 안내하는 에러 메시지를 **MUST** 출력한다.

🟢 **[G-SFR-INIT-003]** MVP
WHEN `.gido/specs/{name}/` 디렉토리가 이미 존재하면,
시스템은 기존 파일을 덮어쓰지 않고 "Spec already exists" 에러를 **MUST** 반환한다.

🔵 **[G-SFR-INIT-004]** Core
WHEN `--from-legacy` 플래그가 지정되면,
시스템은 기존 코드베이스를 분석하여 EARS 형식의 초기 requirements.md를 **SHOULD** 자동 생성한다.

🟢 **[G-SFR-INIT-005]** MVP
IF `.gido/` 루트 디렉토리가 존재하지 않으면,
시스템은 `gido project init` 명령 전에 `gido init`을 먼저 실행하라는 안내를 **MUST** 출력한다.

🟡 **[G-SFR-INIT-006]** Product
WHEN 초기화가 성공적으로 완료되면,
시스템은 생성된 파일 목록과 다음 단계(validate, plan) 안내를 **SHALL** 출력한다.

---

## Overview

Creates the initial GIDO spec directory structure for a new project or feature. This is the starting point for all spec-driven development work.

**Core principle**: Every feature starts with a clear spec structure.

## 실행 흐름

```
사용자: gido project init <name> [--from-legacy]
    ↓
[Step 1] 입력 검증
    ├─ name이 kebab-case인가? ──NO──→ 에러: "Invalid name. Use kebab-case (e.g., user-auth)"
    ├─ .gido/ 디렉토리 존재하는가? ──NO──→ 에러: "Run 'gido init' first"
    └─ .gido/specs/{name}/ 이미 존재하는가? ──YES──→ 에러: "Spec already exists"
    ↓
[Step 2] 디렉토리 생성
    ├─ .gido/specs/{name}/ 생성
    ├─ --from-legacy? ──YES──→ [Step 2a] 레거시 코드 분석 → 스펙 추출
    └─ --from-legacy? ──NO──→ [Step 2b] 빈 템플릿에서 생성
    ↓
[Step 3] 템플릿 파일 작성
    ├─ requirements.md  (EARS + RFC 2119 형식)
    ├─ design.md        (기술 설계 문서)
    ├─ tasks.md         (구현 태스크 목록)
    └─ metadata.json    (스펙 메타데이터)
    ↓
[Step 4] 완료 보고
    ├─ 생성된 파일 목록 출력
    └─ 다음 단계 안내 (validate → plan → implement)
```

## When to Use

**사용 시점:**
- 새로운 기능 개발 시작
- 새 프로젝트 생성
- 사용자 스토리 작업 시작
- 레거시 코드에서 스펙 추출 필요

**사용하지 않을 때:**
- 스펙이 이미 존재 (`/gido:spec` 사용)
- 비기술적 프로젝트 계획 (`/gido:chobo new` 사용)

## CLI Command

```bash
gido project init <name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `name` | string | Yes | Feature/project name (kebab-case) |

## Options

| Option | Type | Description |
|--------|------|-------------|
| `--from-legacy` | flag | Extract spec from existing codebase |

## 금지 사항

- **절대** 기존 스펙 디렉토리를 자동 덮어쓰지 않는다 (NEVER overwrite existing specs)
- **절대** `name`에 공백, 대문자, 언더스코어를 허용하지 않는다
- **절대** `.gido/` 외부 경로에 스펙 파일을 생성하지 않는다
- **절대** `--from-legacy` 모드에서 원본 소스코드를 수정하지 않는다

## What It Creates

```
.gido/specs/{name}/
├── requirements.md   # EARS + RFC 2119 requirements
├── design.md         # Technical design
├── tasks.md          # Implementation tasks
└── metadata.json     # Spec metadata
```

### Step 1: 입력 검증

name 인자를 검증한다:
- kebab-case 패턴 (`^[a-z][a-z0-9]*(-[a-z0-9]+)*$`) 일치 확인
- `.gido/` 루트 디렉토리 존재 여부 확인
- `.gido/specs/{name}/` 중복 존재 여부 확인
- `--force` 플래그가 지정된 경우 중복 검사를 건너뛰고 기존 파일을 **SHALL** 백업 후 덮어쓴다
- `--tier` 옵션이 유효한 값(mvp, core, product, rfp)인지 **MUST** 검증한다

[Gate: 검증 실패 시 즉시 종료, 에러 메시지 출력]
[Gate: name이 예약어(test, config, data)와 충돌하면 경고 출력]

### Step 2: 디렉토리 및 템플릿 생성

조건부 분기:
- `--from-legacy` 플래그 **있음**: 기존 코드를 분석하여 스펙 자동 추출
- `--from-legacy` 플래그 **없음**: 빈 템플릿에서 파일 생성
- `--template minimal` 플래그: requirements.md만 생성하고 나머지는 생략
- `--template full` 플래그: 추가로 acceptance-criteria.md, test-plan.md도 생성

[Gate: 파일 시스템 쓰기 실패 시 부분 생성 파일 정리 후 에러 반환]
[Gate: 템플릿 디렉토리 미존재 시 기본 내장 템플릿으로 폴백]

### Step 3: 완료 확인 및 다음 단계 안내

생성된 파일 4개 모두 존재하는지 검증 후 사용자에게 결과를 보고한다.
metadata.json에 `--tier` 값이 올바르게 기록되었는지 **MUST** 확인한다.

[Gate: 파일 개수 불일치 시 부분 생성 경고 + 재시도 안내]

## Usage Examples

### Basic Feature Creation

```bash
gido project init user-auth
```

**출력:**
```
✅ .gido/specs/user-auth/requirements.md 생성
✅ .gido/specs/user-auth/design.md 생성
✅ .gido/specs/user-auth/tasks.md 생성
✅ .gido/specs/user-auth/metadata.json 생성

다음 단계:
1. requirements.md를 EARS 형식으로 편집
2. 실행: gido spec validate user-auth
3. 구현 계획: gido project workflow plan user-auth
```

### Legacy Code Extraction

```bash
gido project init payment-system --from-legacy
```

Analyzes existing code and generates initial spec files.

### Non-Technical Projects

For PMs, designers, or non-developers, use Chobo mode:

```bash
gido chobo new marketing-campaign
```

## Template Structure

### requirements.md Template

```markdown
# {NAME} Requirements

## Overview
- **Purpose**: [Why this feature exists]
- **Scope**: [What's included/excluded]

## Functional Requirements

### [G-SFR-{CATEGORY}-{NNN}] [Tier] [Feature Name]
WHEN [condition/event]
THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)

Example:
WHEN user submits valid credentials
THE SYSTEM SHALL issue JWT token (MUST)

## Non-Functional Requirements
### Performance
### Security
### Reliability

## Constraints
```

## Constitution Compliance

When writing requirements, follow these rules:

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | Use EARS + RFC 2119 notation |
| **K-SPEC-002** | HIGH | Define clear acceptance criteria |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |

## 에러 처리

| 에러 상황 | 에러 메시지 | 복구 방법 |
|-----------|------------|-----------|
| name이 kebab-case가 아님 | `Error: Invalid name "{name}". Use kebab-case (e.g., user-auth)` | 올바른 형식으로 재실행 |
| `.gido/` 미존재 | `Error: .gido/ not found. Run 'gido init' first.` | `gido init` 실행 후 재시도 |
| 스펙 디렉토리 이미 존재 | `Error: Spec "{name}" already exists at .gido/specs/{name}/` | 기존 스펙 사용 또는 삭제 후 재실행 |
| 템플릿 디렉토리 미존재 | `Error: Template directory not found at .gido/templates/` | `.gido/templates/` 복원 또는 `gido init` 재실행 |
| 디스크 쓰기 실패 | `Error: Failed to create spec files. Check disk space and permissions.` | 권한/공간 확인 후 재시도 |
| `--from-legacy` 코드 없음 | `Error: No source code found for legacy extraction.` | 소스코드 경로 확인 |

## 엣지 케이스

- **빈 이름**: `gido project init ""` → 에러 반환, 빈 문자열 금지
- **매우 긴 이름**: 255자 초과 시 파일 시스템 제한으로 에러 반환
- **특수문자 포함**: `gido project init my@feature` → kebab-case 검증에서 거부
- **동시 실행**: 두 프로세스가 동시에 같은 name으로 init 시도 → 먼저 완료된 쪽이 성공, 나중 쪽은 "already exists" 에러
- **읽기 전용 파일 시스템**: `.gido/`가 읽기 전용 마운트인 경우 → 쓰기 실패 에러 반환
- **기존 스펙 세트가 존재하는 상태에서 `--force` 없이 재실행**: 기존 파일 보호, 대안으로 `--force` 플래그 안내 **SHOULD**
- **`--from-legacy` 대상 코드 변경 요청 발생**: 레거시 분석 중 원본 소스는 **MUST NOT** 수정 — 읽기 전용 모드 강제
- **스펙 이름이 기존 대안 스펙과 유사한 경우**: 유사 이름 목록을 출력하여 중복 방지 **SHOULD**

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Write detailed spec content |
| `/gido:check:spec` | Validate spec format |
| `/gido:project:plan` | Create implementation plan |
| `/gido:chobo new` | Non-technical project setup |

## Workflow Context

### Standard Development Flow

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:project:plan"]
    C --> D["/gido:code:create"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

### After Initialization

1. **Write Requirements**: Edit `requirements.md` with EARS format
2. **Validate**: Run `/gido:check:spec {name}`
3. **Plan**: Run `/gido:project:plan {name}`
4. **Implement**: Run `/gido:code:create {name}`

## 최종 출력

초기화 성공 시 다음 형식으로 출력한다:

```
=== GIDO Project Init: {name} ===

✅ Created:
  - .gido/specs/{name}/requirements.md
  - .gido/specs/{name}/design.md
  - .gido/specs/{name}/tasks.md
  - .gido/specs/{name}/metadata.json

📋 Next Steps:
  1. Edit requirements: .gido/specs/{name}/requirements.md
  2. Validate spec:     gido spec validate {name}
  3. Plan implementation: gido project plan {name}
  4. Start coding:      gido code create {name}
```

초기화 실패 시:
```
=== GIDO Project Init: FAILED ===

❌ Error: {에러 메시지}
💡 Hint: {복구 방법}
```

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec already exists" | Use existing spec or delete `.gido/specs/{name}/` |
| "Invalid name" | Use kebab-case (e.g., `user-auth` not `userAuth`) |
| "Template not found" | Check `.gido/templates/` directory exists |

## 에이전트 연동 (Agent Invocation)

`gido project init`는 내부적으로 다음 에이전트를 호출할 수 있다:

| 단계 | 호출 대상 | 목적 |
|------|-----------|------|
| 레거시 분석 | `gido:analyze:reverse` 에이전트 호출 | 기존 코드에서 스펙 역추출 |
| 템플릿 생성 | `gido:spec` Agent 도구 | EARS 형식 템플릿 자동 채움 |
| 검증 | `gido:check:spec` 에이전트 호출 | 생성된 스펙 형식 검증 |

### Agent 도구 상세

- **에이전트 호출 시점**: `--from-legacy` 플래그 사용 시 `analyze:reverse` 에이전트를 자동 호출하며, 에이전트 호출 실패 시 빈 템플릿으로 폴백한다.
- **Agent 도구 출력**: 역추출 Agent 도구의 출력은 requirements.md에 직접 기록되며, 사용자 검토를 **MUST** 요청한다.

## Tips

- **Naming**: Use kebab-case for feature names (`payment-gateway` not `PaymentGateway`)
- **Scope**: Keep specs focused. One spec = one cohesive feature
- **Legacy**: `--from-legacy` works best with Rust code (syn parser), partial support for other languages
