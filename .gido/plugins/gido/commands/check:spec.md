---
name: gido:check:spec
description: Use when validating spec format, checking EARS + RFC 2119 compliance and completeness
cli_command: gido check spec [name]
category: check
arguments:
  - name: name
    description: Spec name to validate
    required: false
    type: string
  - name: --strict
    description: Treat warnings as errors
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix common issues
    required: false
    type: boolean
examples:
  - command: gido check spec user-auth
    description: Validate user-auth spec format
  - command: gido check spec --strict
    description: Validate all specs with strict mode
related:
  - gido:spec
  - gido:code:create
  - gido:project:plan
workflows:
  - name: "Spec Validation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:check:spec - Spec Format Validation

## Overview

Validate spec files for EARS + RFC 2119 format compliance, completeness, and clarity. Catches common issues before implementation.

**Core principle**: Fix spec issues before writing code.

## When to Use

**Use when:**
- After writing or editing spec requirements
- Before starting implementation
- After modifying existing spec
- In CI/CD pipeline as quality gate

**Don't use when:**
- Just viewing spec (use `/gido:util:list specs` instead)
- Non-technical review (use `/gido:spec-check` for iterative review)

## CLI Command

```bash
gido check spec [name] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `name` | string | No | Spec name (validates all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--strict` | flag | Treat warnings as errors | false |
| `--fix` | flag | Auto-fix common issues | false |

## Validation Checks

### 1. EARS Format Compliance

**Required Pattern:**
```markdown
WHEN [condition/event]
THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)
```

**Checks:**
- ✅ `WHEN` clause present
- ✅ `THE SYSTEM SHALL/MUST/SHOULD/MAY` present
- ✅ Parenthetical keyword included
- ❌ Missing condition
- ❌ Missing keyword
- ❌ Wrong syntax (`SYSTEM MUST` → `THE SYSTEM SHALL MUST`)

### 2. RFC 2119 Keywords

| Keyword | Meaning | Exceptions Allowed |
|----------|---------|-------------------|
| `MUST` / `SHALL` | Absolute requirement | No |
| `SHOULD` | Strongly recommended | Yes, with rationale |
| `MAY` | Optional | Yes |

**Checks:**
- ✅ Keyword after `SHALL`
- ✅ Consistent use (no mixing `MUST`/`SHALL` in same requirement)
- ❌ Missing keyword
- ❌ Wrong keyword (`CAN`, `WILL` not valid)

### 3. Requirement ID Format

**Required Pattern:**
```markdown
[G-{CATEGORY}-{SUBCATEGORY}-{NNN}]
```

**Categories:**
- `SFR`: Functional Requirements
- `DAR`: Data Requirements
- `SER`: Service/Security
- `PER`: Performance
- `TER`: Test Requirements
- `COR`: Constitution/Compliance

**Checks:**
- ✅ Unique IDs
- ✅ Sequential numbering
- ❌ Duplicate IDs
- ❌ Invalid format

### 4. Tier System

| Icon | Tier | Meaning |
|------|------|---------|
| ✅ | MVP | Minimum viable, must implement |
| 🔵 | Core | Core functionality, first release |
| 🟡 | Product | Product enhancement, future |
| 🔴 | RFP | Proposal level, future consideration |

**Checks:**
- ✅ Tier icon present
- ✅ At least one MVP (✅) requirement
- ❌ All requirements are RFP (🔴)

### 5. Completeness

**Required Sections:**
- [x] Overview (purpose, scope)
- [x] Functional Requirements (at least 1 MVP)
- [x] Metadata (spec_id, version, tier, status)

**Optional Sections:**
- Non-Functional Requirements
- Constraints
- Design Document

### 6. Constitution Compliance

| Rule | Severity | Description |
|------|----------|-------------|
| **G-COR-CONST-001** | CRITICAL | Include constitution compliance requirements |
| **G-SER-AI-001** | CRITICAL | AI-generated content labeling (if applicable) |
| **G-SER-PII-001** | CRITICAL | PII warning (if external data) |

## Usage Examples

### Validate Single Spec

```bash
gido check spec user-auth
```

**Output:**
```markdown
## Spec Validation: user-auth

### Format Checks
✅ EARS syntax: 8/8 valid
✅ RFC 2119: 8/8 valid
✅ Requirement IDs: 8/8 unique
✅ Tier distribution: 5 MVP, 2 Core, 1 Product

### Completeness
✅ Overview section: Complete
✅ Functional requirements: 8 (5 MUST, 2 SHOULD, 1 MAY)
⚠️ Non-functional requirements: Missing (recommended)

### Constitution Compliance
✅ G-COR-CONST-001: Included

### Overall: ✅ PASS (2 warnings)
```

### Strict Mode

```bash
gido check spec user-auth --strict
```

Treats all warnings as errors. Use in CI/CD pipeline.

### Auto-Fix

```bash
gido check spec user-auth --fix
```

Automatically fixes common issues:
- Missing `THE` before `SYSTEM SHALL`
- Missing parenthetical keywords
- Standard formatting

### Validate All Specs

```bash
gido check spec
```

Checks all specs in `.gido/specs/`.

## Validation Results

### PASS Condition

All required checks pass:
```
✅ EARS format compliance
✅ RFC 2119 keyword usage
✅ Requirement ID uniqueness
✅ Tier distribution (at least 1 MVP)
✅ Completeness (overview + requirements)
✅ Constitution compliance
```

### FAIL Conditions

Any critical check fails:
```
❌ EARS format: 3 errors
❌ RFC 2119: 2 errors
❌ Requirement IDs: 1 duplicate
❌ Completeness: overview missing
```

### Error Categories

| Category | Icon | Blocks Implementation? |
|----------|------|-------------------------|
| CRITICAL | 🔴 | Yes |
| HIGH | 🟠 | Yes |
| MEDIUM | 🟡 | Warning only |
| LOW | 🔵 | Info only |

## Common Issues and Fixes

### EARS Format Issues

| Issue | Example | Fix |
|-------|---------|-----|
| Missing `WHEN` | `SYSTEM SHALL login` | Add: `WHEN user requests login THE SYSTEM SHALL login` |
| Missing keyword | `THE SYSTEM SHALL respond` | Add: `(MUST/SHOULD/MAY)` |
| Wrong subject | `USER SHALL login` | Change to: `THE SYSTEM SHALL enable user login` |

### RFC 2119 Issues

| Issue | Example | Fix |
|-------|---------|-----|
| Invalid keyword | `SYSTEM CAN login` | Use: `SYSTEM MAY login` |
| Missing keyword | `THE SYSTEM SHALL` | Add: `(MUST/SHOULD/MAY)` |
| Inconsistent use | Mixing `MUST`/`SHALL` | Use consistent keyword |

### ID Issues

| Issue | Example | Fix |
|-------|---------|-----|
| Duplicate ID | Two `G-SFR-001` | Renumber second to `G-SFR-002` |
| Invalid format | `SFR-001` (missing G-) | Use: `G-SFR-001` |
| Non-sequential | `001`, `003`, `005` | Renumber: `001`, `002`, `003` |

## Constitution Compliance

When validating, ensure these rules are included:

| Rule | Severity | Check |
|------|----------|-------|
| **K-SPEC-001** | CRITICAL | Requirements use EARS + RFC 2119 |
| **K-SPEC-002** | HIGH | Clear acceptance criteria |
| **K-SPEC-003** | HIGH | Scope limited to target tier |
| **K-SPEC-004** | CRITICAL | Constitution compliance included |
| **K-SEC-001** | CRITICAL | No hardcoded secrets in requirements |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Write/edit spec requirements |
| `/gido:code:create` | Generate code from validated spec |
| `/gido:project:plan` | Create implementation plan |
| `/gido:analyze:gap` | Check spec vs code gap |
| `/gido:code:fix` | Auto-fix spec issues |

## Workflow Context

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:check:spec"]
    B -->|PASS| C["/gido:project:plan"]
    B -->|FAIL| D["Fix issues"]
    D --> B
```

## Tips

- **Validate Early**: Catch issues before implementation
- **Use Strict Mode**: In CI/CD for quality gates
- **Auto-Fix First**: Try `--fix` before manual editing
- **Check Tier**: Ensure at least one MVP (✅) requirement
- **Review Warnings**: HIGH issues should be addressed

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check `.gido/specs/{name}/requirements.md` exists |
| "Parse error" | Check YAML frontmatter syntax |
| "EARS validation failed" | Review `WHEN ... THE SYSTEM SHALL ... (MUST)` format |
| "Duplicate ID found" | Renumber requirements sequentially |
| "No MVP requirements" | Add at least one ✅ tier requirement |

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | All validations passed |
| 1 | Critical errors found |
| 2 | High severity issues found (in strict mode) |
| 3 | File not found or parse error |
