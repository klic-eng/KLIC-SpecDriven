---
name: gido:quality
description: Use when running comprehensive quality checks (TRUST+ 5 framework, code quality, security)
cli_command: gido quality <action> [options]
category: quality
arguments:
  - name: action
    description: Quality action (trust, check, fix, report, ddd, security)
    required: true
    type: string
  - name: path
    description: Target file or directory
    required: false
    type: string
  - name: --strict
    description: Strict mode (80+ score required)
    required: false
    type: boolean
  - name: --threshold
    description: Minimum passing score (0-100)
    required: false
    type: number
examples:
  - command: gido quality trust
    description: Check spec quality (TRUST+ 5)
  - command: gido quality check src/
    description: Check code quality (10 rules)
  - command: gido quality report --format html
    description: Generate quality report
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:quality:report
workflows:
  - name: "Quality Workflow"
    steps:
      - gido:quality trust
      - gido:quality check
      - gido:quality fix
      - gido:quality report
---

# /gido:quality - Quality Management Hub

## Overview

Comprehensive quality management using the TRUST+ 5 framework. Covers spec quality, code quality, security analysis, and automated fixing.

**Core principle**: Quality is measurable. TRUST+ 5 provides objective quality metrics.

## When to Use

**Use when:**
- Assessing overall project quality
- Running quality gates
- Generating quality reports
- Auto-fixing code issues
- CI/CD quality checks

**Don't use when:**
- Quick spec check (use `gido check spec` instead)
- Security-only scan (use `gido check security` instead)

## CLI Command

```bash
gido quality <action> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | Yes | Action: trust, check, fix, report, security |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `path` | string | Target file or directory | Current directory |
| `--strict` | flag | Require 80+ score to pass | false |
| `--threshold` | number | Minimum passing score (0-100) | 70 |
| `--format` | string | Output: text, json, html, markdown | text |
| `--output` | string | Save report to file | stdout |
| `--autofix` | flag | Auto-fix safe issues | false |

## Quality Actions

### 1. TRUST+ 5 (`trust`)

Spec quality assessment using TRUST+ 5 framework:

```bash
gido quality trust
```

**TRUST+ 5 Metrics:**

| Metric | Weight | Description | Calculation |
|--------|--------|-------------|-------------|
| **T_map** (Traceability) | 20% | Requirements mapped to code | (Mapped / Total) × 100 |
| **R_syntax** (EARS Syntax) | 20% | EARS + RFC 2119 compliance | Syntax score |
| **U_std** (Standards) | 20% | Template structure compliance | Template adherence |
| **S_sec** (Security) | 20% | Security requirements coverage | Security reqs / Total |
| **T_cov** (Coverage) | 20% | Test coverage & TDD | (Cov + TDD) / 2 |

**Output:**
```markdown
## TRUST+ 5 Quality Score: 82/100

### Breakdown
| Metric | Score | Weight | Weighted |
|--------|-------|--------|---------|
| T_map (Traceability) | 85% | 20% | 17.0 |
| R_syntax (EARS Syntax) | 90% | 20% | 18.0 |
| U_std (Standards) | 75% | 20% | 15.0 |
| S_sec (Security) | 80% | 20% | 16.0 |
| T_cov (Coverage) | 80% | 20% | 16.0 |
| **Total** | **82%** | **100%** | **82.0** |

### Status: ✅ PASS (threshold: 70)

### Recommendations
- Improve template structure usage (+5% potential)
- Add security requirements to gaps (+10% potential)
```

### 2. Code Quality Check (`check`)

10-rule code quality analysis:

```bash
gido quality check src/
```

**Quality Rules:**

| ID | Rule | Severity | Description |
|----|------|----------|-------------|
| Q-001 | No Hardcoded Secrets | CRITICAL | Secrets in code |
| Q-002 | No SQL Injection | CRITICAL | SQL injection vulnerabilities |
| Q-003 | No Command Injection | CRITICAL | Command injection vulnerabilities |
| Q-004 | No XSS | CRITICAL | XSS vulnerabilities |
| Q-005 | Max Complexity | MEDIUM | Cyclomatic complexity ≤ 10 |
| Q-006 | Max Nesting | HIGH | Nesting depth ≤ 4 |
| Q-007 | Max Function Length | HIGH | Function length ≤ 50 lines |
| Q-008 | Max Parameters | MEDIUM | Parameters ≤ 5 |
| Q-009 | No TODO/FIXME | LOW | TODO comments present |
| Q-010 | No Console Log | LOW | Debug statements present |

**Output:**
```markdown
## Code Quality Check: src/

### Summary
| Severity | Count | Status |
|----------|-------|--------|
| CRITICAL | 0 | ✅ PASS |
| HIGH | 2 | ⚠️ WARNING |
| MEDIUM | 5 | ⚠️ WARNING |
| LOW | 12 | ℹ️ INFO |

### Issues Found

#### CRITICAL (0)
None

#### HIGH (2)
- Q-006: Max nesting exceeded
  - src/auth/login.rs:42 - Nesting depth: 5 (limit: 4)
  - src/api/handler.rs:78 - Nesting depth: 6 (limit: 4)

#### MEDIUM (5)
- Q-008: Too many parameters
  - src/services/user.rs:15 - 7 parameters (limit: 5)

### Score: 75/100
```

### 3. Auto-Fix (`fix`)

Automatically fix safe quality issues:

```bash
gido quality fix src/
```

**Auto-Fixable Issues:**

| Issue | Fix | Safety |
|-------|-----|--------|
| Console log | Remove line | ✅ Safe |
| TODO comment | Remove line | ✅ Safe |
| Trailing whitespace | Trim | ✅ Safe |
| Extra blank lines | Normalize | ✅ Safe |

**Not Auto-Fixed:**

| Issue | Reason |
|-------|--------|
| Hardcoded secrets | Security risk |
| SQL injection | Logic change needed |
| High complexity | Refactoring required |

**Output:**
```markdown
## Auto-Fix: src/

### Fixed: 8 issues
✅ Removed console.log (3)
✅ Removed TODO comments (4)
✅ Trimmed trailing whitespace (1)

### Skipped: 7 issues (manual fix required)
⚠️ Hardcoded secrets (2) - Security risk
⚠️ High complexity (3) - Refactoring needed
⚠️ SQL injection (2) - Logic change needed

### Dry-run mode: Use --dry-run to preview
```

### 4. Quality Report (`report`)

Generate comprehensive quality report:

```bash
gido quality report --format html --output quality-report.html
```

**Report Sections:**
- Executive Summary
- TRUST+ 5 Scores
- Code Quality Analysis
- Security Assessment
- Test Coverage
- Recommendations
- Trend Analysis

### 5. Security Scan (`security`)

OWASP Top 10 security analysis:

```bash
gido quality security src/
```

See `/gido:check:security` for details.

## Workflow

```
gido quality trust      → Check spec quality
         ↓
gido quality check      → Check code quality
         ↓
gido quality fix        → Auto-fix safe issues
         ↓
gido quality report     → Generate report
```

## Strict Mode

```bash
gido quality trust --strict
```

Requires 80+ score to pass. Exits with code 1 if below threshold.

## Custom Threshold

```bash
gido quality trust --threshold 90
```

Sets custom passing score (0-100).

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:quality` | Detailed code quality check |
| `/gido:check:compliance` | Constitution compliance |
| `/gido:check:security` | OWASP Top 10 security |
| `/gido:quality:report` | Generate reports |

## Tips

- **TRUST+ First**: Run `trust` to assess spec quality
- **Fix What You Can**: Use `fix` for auto-fixable issues
- **Generate Reports**: Use `report` for documentation
- **Set Thresholds**: Use `--threshold` for quality gates
- **Track Trends**: Run regularly to measure improvement

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Score below threshold" | Fix issues or adjust threshold |
| "Cannot fix issue" | Manual fix required for security/logic |
| "Report generation failed" | Check output directory permissions |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Quality checks passed | Continue |
| 1 | Quality checks failed | Fix issues |
| 2 | Invalid action | Use trust, check, fix, report, security |
| 3 | Path not found | Check target path |

## Quality Trends

Track quality over time:

```bash
# Run weekly
gido quality trust --output weekly/quality-$(date +%Y%m%d).json
```

**Trend Analysis:**
```
Quality Score Trend
Week 1: 65 → Week 2: 72 → Week 3: 78 → Week 4: 82
```
