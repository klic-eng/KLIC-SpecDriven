---
name: gido
description: GIDO Spec-Driven Development - EARS + RFC 2119 based requirements engineering with TDD workflow. Triggers on spec writing, planning, implementation, review, and verification tasks.
allowed-tools: Read, Write, Edit, Glob, Grep, Bash, Task
version: 0.1.0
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
| `/gido:amen` | Convert spec to code via TDD |
| `/gido:implement` | Sequential task implementation |
| `/gido:tdd` | RED-GREEN-REFACTOR cycle |
| `/gido:review` | Code review against spec |
| `/gido:verify` | Final verification |
| `/gido:fix` | Fix build/type/runtime errors |
| `/gido:debug` | Systematic debugging |
| `/gido:progress` | View progress dashboard |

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
| TEST_001 | Write failing test before production code |
| TEST_002 | No merge without tests |
| SPEC_001 | No implementation without spec |
| SEC_001 | No hardcoded secrets |

---

## Advanced Topics

### 21-Question Planning

Use `--21questions` flag for detailed requirements gathering:

1. What are we implementing?
2. Why is it needed?
3. Who will use it?
4. Core features? (-> MVP)
5. Extended features? (-> Core/Product)
6. Future plans? (-> RFP)
7. Input/Output?
8. Data model?
9. API endpoints?
10. Dependencies?
...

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

---

## Related Skills

- `gido/spec` - Detailed spec writing guide
- `gido/plan` - Planning methodology
- `gido/tdd` - TDD implementation patterns
- `gido/review` - Code review checklist
