---
name: gido:code:review
description: Use when reviewing code for spec compliance, TDD verification, and quality standards
cli_command: gido code review [path]
category: code
arguments:
  - name: path
    description: File or directory to review
    required: false
    type: string
  - name: --staged
    description: Review only staged changes
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings as errors)
    required: false
    type: boolean
examples:
  - command: gido code review src/auth/
    description: Review auth module code
  - command: gido code review --staged
    description: Review staged changes only
related:
  - gido:code:create
  - gido:verify
  - gido:check:quality
  - superpowers:requesting-code-review
workflows:
  - name: "Code Review Workflow"
    steps:
      - gido:code:create
      - gido:tdd
      - gido:code:review
      - gido:verify
---

# /gido:code:review - Code Review

## Overview

Review implemented code for spec compliance, TDD verification, and quality standards. Ensures implementation matches requirements.

**Core principle**: Every code change should be reviewed before merge.

## When to Use

**Use when:**
- After implementing feature from spec
- Before committing changes
- Reviewing pull request
- During code quality check

**Don't use when:**
- Just viewing code (use editor instead)
- Analyzing code structure (use `/gido:code:analyze`)
- Checking quality only (use `/gido:check:quality`)

## CLI Command

```bash
gido code review [path] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `path` | string | No | File or directory to review (default: all changes) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--staged` | flag | Review only staged git changes | false |
| `--strict` | flag | Treat warnings as errors | false |

## Review Categories

### 1. Spec Compliance

**Checks:**
- ✅ MUST requirements implemented
- ✅ SHOULD requirements considered
- ✅ No extra features beyond spec
- ✅ Requirements mapped to code

**Issues:**
| Severity | Description | Example |
|----------|-------------|---------|
| 🔴 CRITICAL | Missing MUST requirement | G-SFR-AUTH-001 not implemented |
| 🟠 HIGH | Extra feature without spec | Added caching not in spec |
| 🟡 MEDIUM | SHOULD not addressed | Performance optimization skipped |

### 2. TDD Verification

**Checks:**
- ✅ Test coverage ≥ 80%
- ✅ All tests passing
- ✅ Tests reflect requirements
- ✅ No test code in production

**Issues:**
| Severity | Description | Example |
|----------|-------------|---------|
| 🔴 CRITICAL | Coverage below 80% | 65% coverage |
| 🔴 CRITICAL | Failing tests | 3 tests failing |
| 🟠 HIGH | Untested requirements | G-SFR-AUTH-002 has no test |
| 🟡 MEDIUM | Test code in src | test helper in main.rs |

### 3. Code Quality

**Checks:**
- ✅ Function size < 50 lines
- ✅ File size < 800 lines
- ✅ Nesting depth < 4 levels
- ✅ Error handling present
- ✅ No `console.log` statements

**Issues:**
| Severity | Threshold | Example |
|----------|----------|---------|
| 🟡 MEDIUM | Function > 50 lines | `process_payment()` is 87 lines |
| 🟡 MEDIUM | File > 800 lines | `auth.rs` is 1245 lines |
| 🟡 MEDIUM | Nesting > 4 levels | Nested if 6 levels deep |
| 🟠 HIGH | No error handling | `unwrap()` without check |
| 🟠 HIGH | console.log found | `console.log("debug")` on line 42 |

### 4. Security

**Checks:**
- ✅ No hardcoded secrets
- ✅ Input validation present
- ✅ SQL injection prevention
- � | XSS prevention

**Issues:**
| Severity | Rule | Example |
|----------|------|---------|
| 🔴 CRITICAL | **K-SEC-001** | `const API_KEY = "sk-..."` |
| 🔴 CRITICAL | SQL injection | User input in query |
| 🟠 HIGH | Missing input validation | Email not validated |
| 🟡 MEDIUM | XSS risk | HTML rendered without sanitize |

### 5. Constitution Rules

| Rule | Severity | Description |
|------|----------|-------------|
| **K-TDD-001** | CRITICAL | Test written before code |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SPEC-001** | CRITICAL | Only spec features implemented |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |

## Usage Examples

### Review Directory

```bash
gido code review src/auth/
```

**Output:**
```markdown
## Code Review: src/auth/

### Spec Compliance
✅ MUST requirements: 5/5 implemented
✅ SHOULD requirements: 2/2 addressed
⚠️ Extra features: 1 (caching - document or remove)

### TDD Verification
✅ Test coverage: 87%
✅ Tests passing: 24/24
✅ Tests reflect requirements: Yes

### Code Quality
✅ Function size: All < 50 lines
✅ File size: All < 800 lines
⚠️ Nesting: 1 location > 4 levels (auth.rs:142)

### Security
✅ No hardcoded secrets
✅ Input validation: Present
✅ SQL injection: Protected
✅ XSS protection: Enabled

### Issues Summary
- CRITICAL: 0
- HIGH: 0
- MEDIUM: 2
- LOW: 1

### Overall: ✅ APPROVED (3 minor issues)
```

### Review Staged Changes

```bash
gido code review --staged
```

Only reviews files staged for commit (useful for pre-commit hooks).

### Strict Mode

```bash
gido code review src/auth/ --strict
```

Treats all MEDIUM issues as HIGH. Use in CI/CD pipeline.

### Review All Changes

```bash
gido code review
```

Reviews all modified files in project.

## Issue Severity Guide

### CRITICAL (🔴) - Must Fix

Blocks merge. Must be fixed before review approval.

Examples:
- Missing MUST requirement
- Test coverage < 80%
- Hardcoded secrets
- Failing tests

### HIGH (🟠) - Should Fix

Should be fixed before merge, with documented justification if not.

Examples:
- Missing input validation
- No error handling
- Extra features without spec

### MEDIUM (🟡) - Nice to Have

Improvement recommendations. Can be deferred with justification.

Examples:
- Function slightly too long
- Minor code duplication
- Missing documentation

### LOW (🔵) - Information Only

Observations or suggestions. No action required.

Examples:
- Variable naming suggestion
- Optimization opportunity
- Style preference

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:code:create` | Generate code from spec |
| `/gido:tdd` | Run TDD cycle |
| `/gido:verify` | Verify implementation complete |
| `/gido:check:quality` | Detailed quality check |
| `/gido:check:security` | Security-focused review |
| `superpowers:requesting-code-review` | Full code review methodology |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C -->|✅ Approve| D["/gido:verify"]
    C -->|❌ Reject| B
```

## Tips

- **Review Early**: Catch issues during TDD, not after
- **Check Spec First**: Verify spec compliance before quality
- **Use Strict Mode**: For important features or CI/CD
- **Document Exceptions**: Why MEDIUM issues were deferred
- **Focus on CRITICAL**: Don't get stuck on LOW issues

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No staged changes" | Stage files with `git add` first |
| "Spec not found" | Ensure `.gido/specs/{name}/requirements.md` exists |
| "Can't calculate coverage" | Run tests first with `cargo test` |
| "Path not found" | Check file/directory path is correct |

## Constitution Compliance

During review, verify these rules are followed:

| Rule | Check |
|------|-------|
| **K-TDD-001** | Tests exist before implementation |
| **K-TDD-002** | No merge without tests passing |
| **K-SPEC-001** | Only features in requirements.md |
| **K-SEC-001** | No hardcoded secrets anywhere |
