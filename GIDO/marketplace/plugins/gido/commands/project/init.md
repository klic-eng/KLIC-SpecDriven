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

## Overview

Creates the initial GIDO spec directory structure for a new project or feature. This is the starting point for all spec-driven development work.

**Core principle**: Every feature starts with a clear spec structure.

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

## What It Creates

```
.gido/specs/{name}/
├── requirements.md   # EARS + RFC 2119 requirements
├── design.md         # Technical design
├── tasks.md          # Implementation tasks
└── metadata.json     # Spec metadata
```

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

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec already exists" | Use existing spec or delete `.gido/specs/{name}/` |
| "Invalid name" | Use kebab-case (e.g., `user-auth` not `userAuth`) |
| "Template not found" | Check `.gido/templates/` directory exists |

## Tips

- **Naming**: Use kebab-case for feature names (`payment-gateway` not `PaymentGateway`)
- **Scope**: Keep specs focused. One spec = one cohesive feature
- **Legacy**: `--from-legacy` works best with Rust code (syn parser), partial support for other languages
