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
- `/gido:code:debug` - Systematic debugging
- `/gido:code:tdd` - Test-driven development
- `/gido:code:review` - Code review and quality checks
- `/gido:spec` - EARS + RFC 2119 spec writing
- `/gido:harness:plan` - Tier-based implementation planning
- `/gido:project:workflow` - Agent orchestration
- `/gido:project:worktree` - Git worktree isolation

---

# GIDO: Spec-Driven Development

GIDO(Get It Done with Order)는 EARS + RFC 2119 기반의 스펙 주도 개발 방법론입니다.

## Quick Reference

### Core Workflow

```
/gido:project:init  ->  /gido:spec  ->  /gido:harness:plan  ->  /gido:code:create  ->  /gido:harness:verify
      시작                스펙 작성          계획 수립               TDD 구현                  검증
```

### Command Overview

| Command | Purpose | CLI Equivalent |
|---------|---------|----------------|
| `/gido:project:init` | Initialize new feature | `gido project init` |
| `/gido:spec` | Write EARS + RFC 2119 requirements | `gido spec new` |
| `/gido:check:spec` | Validate spec format | `gido check spec` |
| `/gido:harness:plan` | Create tier-based implementation plan | `gido harness plan` |
| `/gido:code:create` | Convert spec to code via TDD | `gido code create` |
| `/gido:project:workflow` | Agent orchestration | `gido project workflow` |
| `/gido:code:tdd` | RED-GREEN-REFACTOR cycle | `gido code tdd` |
| `/gido:code:review` | Code review against spec | `gido code review` |
| `/gido:harness:verify` | Final verification | `gido harness verify` |
| `/gido:code:fix` | Fix build/type/runtime errors | `gido code fix` |
| `/gido:code:debug` | Systematic debugging | `gido code debug` |
| `/gido:check:quality` | Quality check & metrics | `gido check quality` |
| `/gido:check:compliance` | KLAW & Constitution compliance | `gido check compliance` |
| `/gido:project:status` | View project status | `gido project status` |
| `/gido:analyze:gap` | Gap analysis (spec vs code) | `gido analyze gap` |
| `/gido:analyze:reverse` | Code → Spec extraction | `gido analyze reverse` |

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
/gido:analyze:reverse scan src/ --name <project>     # Code -> Spec generation
/gido:analyze:reverse review <name>                  # Review generated specs
/gido:analyze:reverse approve <name>                 # Approve specs
/gido:analyze:reverse finalize <name>                # Finalize
```

### Integration with GIDO CLI

```bash
# Core commands
gido spec list              # List all specs
gido code create <spec>     # Code generation
gido check quality src/     # Quality check
gido analyze gap <spec>     # Gap analysis
gido project init <name>    # Initialize project
gido web start              # Start web dashboard
```

---

## Related Skills

- `gido:spec` - Detailed spec writing guide
- `gido:harness:plan` - Planning methodology
- `gido:code:tdd` - TDD implementation patterns
- `gido:code:create` - Spec-to-code generation
- `gido:code:review` - Code review checklist
- `gido:check:quality` - Quality gates and metrics
- `gido:check:compliance` - KLAW compliance checking

## Agents

| Agent | Purpose | Command |
|-------|---------|---------|
| `axis` | 프로젝트 관리/오케스트레이션 | Task(axis) |
| `ratio` | 분석/학습 | Task(ratio) |
| `veritas` | 검증/검사 | Task(veritas) |
| `corpus` | 코드 구현 | Task(corpus) |
| `contra` | 리스크 식별 | Task(contra) |
| `radix` | 제1원리 분석 | Task(radix) |
| `astra` | 혁신 제안 | Task(astra) |
| `lex` | 원칙 수호 | Task(lex) |
| `summa` | 변증법적 통합 | Task(summa) |
