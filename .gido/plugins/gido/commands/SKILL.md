---
name: gido
description: GIDO 스펙 기반 개발 — 스펙 작성부터 TDD 구현까지
allowed-tools: Read, Write, Edit, Glob, Grep, Bash, Task
version: 0.3.0
status: active
---

## Available Sub-Skills

Use these individual skills for specific tasks:
- `/gido:brainstorm` - Brainstorming and idea refinement
- `/gido:debug` - Systematic debugging
- `/gido:flow` - Parallel agent orchestration
- `/gido:plan` - Tier-based implementation planning
- `/gido:review` - Code review and quality checks
- `/gido:spec` - EARS + RFC 2119 spec writing
- `/gido:tdd` - Test-driven development
- `/gido:worktree` - Git worktree isolation

Chobo (for PMs/Planners):
- `/chobo` - PDCA-based simplified spec workflow

---

# GIDO: Spec-Driven Development

GIDO(Get It Done with Order)는 EARS + RFC 2119 기반의 스펙 주도 개발 방법론입니다.

## Quick Reference

### Core Workflow

```
/gido:start   ->  /gido:spec   ->  /gido:plan   ->  /gido:code-create   ->  /gido:verify
   시작            스펙 작성        계획 수립        TDD 구현               검증
```

### Command Overview

| Command | Purpose | CLI Equivalent |
|---------|---------|----------------|
| `/gido:start` | Initialize new feature | `gido project init` |
| `/gido:spec` | Write EARS + RFC 2119 requirements | `gido spec new` |
| `/gido:spec-check` | Validate spec format | `gido check spec` |
| `/gido:plan` | Create tier-based implementation plan | `gido project workflow plan` |
| `/gido:code-create` | Convert spec to code via TDD | `gido code create` |
| `/gido:flow` | Parallel agent orchestration | `gido project workflow feature` |
| `/gido:tdd` | RED-GREEN-REFACTOR cycle | `gido tdd` |
| `/gido:review` | Code review against spec | `gido code review` |
| `/gido:verify` | Final verification | `gido verify` |
| `/gido:fix` | Fix build/type/runtime errors | `gido code fix` |
| `/gido:debug` | Systematic debugging | `gido debug` |
| `/gido:quality` | Quality check & metrics | `gido check quality` |
| `/gido:compliance` | KLAW & Constitution compliance | `gido check compliance` |
| `/gido:progress` | View progress dashboard | `gido project status` |
| `/gido:gap-analyze` | Gap analysis (spec vs code) | `gido analyze gap` |
| `/gido:reverse` | Code → Spec extraction | `gido analyze reverse` |

### Tier System

| Icon | Tier | Meaning | Priority |
|------|------|---------|----------|
| (MVP) | MVP | Minimum viable, must implement | 1st |
| (Core) | Core | Core feature, first release | 2nd |
| (Product) | Product | Product feature, later | 3rd |
| (RFP) | RFP | Proposal level, future | 4th |

### EARS + RFC 2119 Format

```
WHEN [condition/event] THE SYSTEM SHALL/MUST/SHOULD/MAY [action]
```

| Keyword | Meaning | Exception |
|---------|---------|-----------|
| MUST/SHALL | Absolutely required | Not allowed |
| SHOULD | Strongly recommended | Needs justification |
| MAY | Optional | Allowed |

---

## Implementation Guide

### Directory Structure

```
.gido/
├── specs/
│   └── {feature}/
│       ├── requirements.md   # EARS + RFC 2119 specs
│       ├── design.md         # Design document
│       └── tasks.md          # Implementation tasks
├── templates/                # Spec templates
└── config/
    └── constitution.toml     # Project rules
```

### Spec Template

```markdown
---
id: feature-name
title: Feature Title
version: 1.0.0
status: draft
---

# {Feature} Requirements

## 1. Overview
- **Purpose**:
- **Scope**:

## 2. Functional Requirements

(MVP) **[G-SFR-001]** MVP: Feature Name
  - WHEN user submits valid data THE SYSTEM SHALL save and return ID (MUST)

(Core) **[G-SFR-002]** Core: Enhancement
  - WHEN condition THE SYSTEM SHOULD perform action (SHOULD)

## 3. Non-Functional Requirements
- Response time under 200ms
- Availability 99.9%

## 4. Constraints
- Node.js 18+ required
```

### TDD Cycle

```
1. RED: Write failing test first
      |
      v
2. GREEN: Minimum code to pass test
      |
      v
3. REFACTOR: Improve code quality (keep tests passing)
```

### Constitution Rules

| Rule | Description |
|------|-------------|
| K-TDD-001 | Write failing test before production code |
| K-TDD-002 | No merge without tests |
| K-SPEC-001 | No implementation without spec |
| K-SEC-001 | No hardcoded secrets |

---

## Advanced Topics

### Reverse Engineering

```bash
/gido:reverse src/              # Code -> Spec generation
/gido:reverse-review            # Review generated specs
/gido:reverse-approve <name>    # Approve specs
/gido:reverse-finalize <name>   # Finalize
```

### Integration with GIDO CLI

```bash
# Install GIDO CLI
cargo install gido

# Core commands (Legacy)
gido spec list              # List all specs
gido gap analyze <spec>     # Gap analysis
gido amen <spec>            # Code generation (deprecated)

# New hierarchical commands
gido code create <spec>     # Code generation (new)
gido check quality src/     # Quality check
gido analyze gap <spec>     # Gap analysis
gido project init <name>    # Initialize project
gido web start              # Start web dashboard
```

---

## Related Skills

- `gido:spec` - Detailed spec writing guide
- `gido:plan` - Planning methodology
- `gido:tdd` - TDD implementation patterns
- `gido:code-create` - Spec-to-code generation
- `gido:review` - Code review checklist
- `gido:quality` - Quality gates and metrics
- `gido:compliance` - KLAW compliance checking

## Agents

| Agent | Purpose | Command |
|-------|---------|---------|
| `gido:spec-writer` | EARS + RFC 2119 스펙 작성 | `/gido:spec` |
| `gido:planner` | 티어 기반 구현 계획 | `/gido:plan` |
| `gido:tdd-implementer` | RED-GREEN-REFACTOR TDD 구현 | `/gido:tdd` |
| `gido:code-reviewer` | 스펙 준수 및 품질 검사 | `/gido:review` |
| `gido:security-reviewer` | 보안 취약점 및 KLAW 검사 | `/gido:compliance` |
| `gido:debug-agent` | 체계적 버그 분석 | `/gido:debug` |
| `gido:quality` | 코드 품질 점검 | `/gido:quality` |
