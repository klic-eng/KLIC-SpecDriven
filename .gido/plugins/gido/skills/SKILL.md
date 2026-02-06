---
name: gido
description: EARS + RFC 2119 스펙 기반 TDD 워크플로우
allowed-tools: Read, Write, Edit, Glob, Grep, Bash, Task
version: 0.2.0
status: active
---

# GIDO: Spec-Driven Development

GIDO(Get It Done with Order)는 EARS + RFC 2119 기반의 스펙 주도 개발 방법론입니다.

## Quick Reference

### Core Workflow

```
/gido:start   ->  /gido:spec   ->  /gido:plan   ->  /gido:amen   ->  /gido:verify
   시작            스펙 작성        계획 수립        TDD 구현         검증
```

### Command Overview

| Command | Purpose |
|---------|---------|
| `/gido:start` | Initialize new feature development |
| `/gido:spec` | Write EARS + RFC 2119 requirements |
| `/gido:plan` | Create tier-based implementation plan |
| `/gido:flow` | Parallel agent orchestration |
| `/gido:amen` | Convert spec to code via TDD |
| `/gido:implement` | Sequential task implementation |
| `/gido:tdd` | RED-GREEN-REFACTOR cycle |
| `/gido:review` | Code review against spec |
| `/gido:verify` | Final verification |
| `/gido:fix` | Fix build/type/runtime errors |
| `/gido:debug` | Systematic debugging |
| `/gido:progress` | View progress dashboard |
| `/gido:compliance` | KLAW & Constitution compliance check |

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
/gido:reverse scan src/      # Code -> Spec generation
/gido:reverse review         # Review generated specs
/gido:reverse approve        # Approve specs
/gido:reverse finalize       # Finalize
```

### Integration with GIDO CLI

```bash
# Install GIDO CLI
cargo install gido

# CLI commands
gido spec list              # List all specs
gido spec parse <feature>   # Parse spec file
gido web start              # Start web dashboard
```

### Service Layer Integration

The GIDO Service Layer provides a clean API for programmatic access:

```rust
use gido::services::{SpecService, CodeService, CheckService};

// Spec operations
let spec_service = SpecService::new();
spec_service.create("user-auth", None, false, false, "src")?;
spec_service.validate(Some("user-auth"), true)?;

// Code operations
let code_service = CodeService::new();
code_service.create("user-auth", true, false, 3, 90, "src", false, false)?;
code_service.fix(None)?;

// Check operations
let check_service = CheckService::new();
check_service.compliance(".")?;
check_service.quality("src", 10, false)?;
check_service.all()?;
```

### Command Migration Guide (v0.2.0)

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido amen` | `gido code create` | ⚠️ Deprecated |
| `gido compliance` | `gido check compliance` | ⚠️ Deprecated |
| `gido quality` | `gido check quality` | ⚠️ Deprecated |
| `gido gap` | `gido analyze gap` | ⚠️ Deprecated |
| `gido reverse` | `gido analyze reverse` | ⚠️ Deprecated |

---

## Related Skills

- `gido/spec` - Detailed spec writing guide
- `gido/plan` - Planning methodology
- `gido/flow` - Parallel agent orchestration
- `gido/tdd` - TDD implementation patterns
- `gido/review` - Code review checklist

## Agents

| Agent | Purpose |
|-------|---------|
| `gido:spec-writer` | EARS + RFC 2119 스펙 작성 |
| `gido:tdd-implementer` | RED-GREEN-REFACTOR TDD 구현 |
| `gido:planner` | 티어 기반 구현 계획 |
| `gido:security-reviewer` | 보안 취약점 및 KLAW 검사 |
| `gido:code-reviewer` | 스펙 준수 및 품질 검사 |
| `gido:debug-agent` | 체계적 버그 분석 |
