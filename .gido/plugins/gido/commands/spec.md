---
name: gido:spec
description: Use when writing or editing spec requirements using EARS + RFC 2119 notation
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

### Example Requirements

```markdown
### [G-SFR-AUTH-001] ✅ MVP: User Login
WHEN user submits valid credentials
THE SYSTEM SHALL issue JWT token (MUST)

### [G-SFR-AUTH-002] ✅ MVP: Password Validation
WHEN user creates password with less than 8 characters
THE SYSTEM SHALL reject with error message (MUST)

### [G-SFR-AUTH-003] 🔵 Core: Remember Me
WHEN user selects "remember me" option
THE SYSTEM SHOULD issue long-lived token (SHOULD)
```

## Tier System

| Icon | Tier | Meaning | Priority |
|------|------|---------|----------|
| ✅ | MVP | Minimum viable feature | 1st (must implement) |
| 🔵 | Core | Core functionality | 2nd (first release) |
| 🟡 | Product | Product enhancement | 3rd (future release) |
| 🔴 | RFP | Proposal level | 4th (future consideration) |

## Category Prefixes

| Prefix | Category | Example |
|--------|----------|---------|
| `G-SFR` | Functional Requirements | G-SFR-AUTH-001 |
| `G-DAR` | Data Requirements | G-DAR-USER-001 |
| `G-SER` | Service/Security | G-SER-AUTH-001 |
| `G-PER` | Performance | G-PER-API-001 |
| `G-TER` | Test Requirements | G-TER-AUTH-001 |
| `G-COR` | Constitution/Compliance | G-COR-CONST-001 |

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

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | Only implement features in requirements.md |
| **K-SPEC-002** | HIGH | Use EARS + RFC 2119 notation |
| **K-SPEC-003** | HIGH | Limit scope to target tier |
| **K-SPEC-004** | CRITICAL | Include constitution compliance requirements |
| **K-SEC-001** | CRITICAL | No hardcoded secrets in requirements |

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

| Issue | Solution |
|-------|----------|
| "Invalid EARS format" | Check: `WHEN ... THE SYSTEM SHALL ...` syntax |
| "Missing RFC 2119 keyword" | Add MUST/SHOULD/MAY after SHALL |
| "Tier mismatch" | Ensure tier icons match priority |
| "Template not found" | Check `.gido/templates/{name}/` exists |
