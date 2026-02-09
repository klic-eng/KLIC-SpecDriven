---
name: gido:check:compliance
description: Use when verifying code complies with GIDO Constitution Chapter 9 and Korean AI Basic Law Chapter 10
cli_command: gido check compliance <action> [path]
category: check
arguments:
  - name: action
    description: Action to perform (check, pii, deepfake, scan, project, report, constitution)
    required: false
    type: string
  - name: path
    description: File or directory to check
    required: false
    type: string
  - name: --chapter9
    description: Check Chapter 9 GIDO development principles only
    required: false
    type: boolean
  - name: --chapter10
    description: Check Chapter 10 Korean AI Basic Law only
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings as errors)
    required: false
    type: boolean
  - name: --verbose
    description: Detailed output
    required: false
    type: boolean
examples:
  - command: gido check compliance project
    description: Check entire project compliance
  - command: gido check compliance pii src/user/
    description: PII scan on user directory
  - command: gido check compliance constitution . --strict
    description: Full constitution check in strict mode
related:
  - gido:check:quality
  - gido:check:security
  - gido:verify
workflows:
  - name: "Compliance Workflow"
    steps:
      - gido:code:create
      - gido:check:compliance
      - gido:check:security
      - gido:verify
---

# /gido:check:compliance - Constitution Compliance Verification

## Overview

Verify code complies with GIDO Constitution v3.0 (Chapter 9: Development Principles) and Korean AI Basic Law 2026 (Chapter 10: AI Ethics & Safety).

**Core principle**: Compliance before commit. Never merge non-compliant code.

## When to Use

**Use when:**
- After implementing feature
- Before creating pull request
- In CI/CD pipeline as quality gate
- When handling user data (PII)
- When using AI-generated content
- Before deployment

**Don't use when:**
- Just running tests (use test runner directly)
- Code quality only (use `/gido:check:quality` instead)
- Security focused only (use `/gido:check:security` instead)

## CLI Command

```bash
gido check compliance <action> [path] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | No | Action: check, pii, deepfake, scan, project, report, constitution |
| `path` | string | No | File or directory to check |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--chapter9` | flag | Check Chapter 9 (GIDO Development) only | false |
| `--chapter10` | flag | Check Chapter 10 (Korean AI Law) only | false |
| `--strict` | flag | Treat warnings as errors | false |
| `--verbose` | flag | Detailed output | false |

## Compliance Scope

### Chapter 9: GIDO Development Principles

| Rule ID | Description | Severity |
|---------|-------------|----------|
| **K-TDD-001** | Test written before production code | CRITICAL |
| **K-TDD-002** | No merge without tests | CRITICAL |
| **K-SPEC-001** | Only implement features in spec | CRITICAL |
| **K-SPEC-002** | Use EARS + RFC 2119 notation | HIGH |
| **K-SEC-001** | No hardcoded secrets | CRITICAL |
| **K-QUAL-001** | Cyclomatic complexity < 10 | HIGH |
| **K-QUAL-002** | DRY principle - minimize duplication | MEDIUM |

### Chapter 10: Korean AI Basic Law (KLAW)

| Rule ID | Description | Severity |
|---------|-------------|----------|
| **KLAW-001** | PII (personal information) protection | ABSOLUTE |
| **KLAW-002** | Deepfake detection and labeling | CRITICAL |
| **KLAW-003** | AI-generated content watermarking | HIGH |
| **KLAW-004** | Bias filtering in AI outputs | HIGH |
| **KLAW-005** | Risk assessment for high-impact AI | CRITICAL |
| **KLAW-020** | Deepfake Red Zone - explicit labeling | ABSOLUTE |
| **KLAW-024** | No ID numbers in AI inputs | ABSOLUTE |
| **KLAW-029** | No medical data in AI inputs | ABSOLUTE |

## Actions

| Action | Description | Use Case |
|--------|-------------|----------|
| `check` | Check single file | Quick file verification |
| `pii` | PII scan | Find personal information |
| `deepfake` | Deepfake scan | Detect synthetic content risks |
| `scan` | Directory scan | Multi-file check |
| `project` | Entire project | Full compliance audit |
| `report` | Generate report | Documentation, PR |
| `constitution` | Full validation | All chapters check |

## Usage Examples

### Project-Wide Check

```bash
gido check compliance project
```

**Output:**
```markdown
## Compliance Check: Project

### Chapter 9: GIDO Development Principles
✅ K-TDD-001: Tests written before code
✅ K-TDD-002: Test coverage ≥ 80%
✅ K-SPEC-001: Spec-based implementation
✅ K-SEC-001: No hardcoded secrets

### Chapter 10: Korean AI Basic Law
✅ KLAW-001: PII protection compliant
✅ KLAW-002: No deepfake content detected
⚠️ KLAW-003: Watermarking recommended for AI content

### Score: 95/100
### Result: ✅ PASS (3 warnings)
```

### PII Scan

```bash
gido check compliance pii src/user/
```

Scans for:
- Resident registration numbers (주민등록번호)
- Passport numbers
- Account/card numbers
- Contact info with names
- Medical records

### Deepfake Check

```bash
gido check compliance deepfake media/
```

Checks for:
- Synthetic media detection
- AI generation labeling
- Consent verification
- Watermark presence

### Constitution Validation

```bash
# Full check (both chapters)
gido check compliance constitution .

# Chapter 9 only (GIDO development)
gido check compliance constitution . --chapter9

# Chapter 10 only (Korean AI Law)
gido check compliance constitution . --chapter10

# Strict mode
gido check compliance constitution . --strict --verbose
```

### Generate Report

```bash
gido check compliance report my-feature --output compliance-report.md
```

Creates detailed compliance report for PR attachment.

## Severity Levels

| Level | Icon | Action | Description |
|-------|------|--------|-------------|
| ABSOLUTE | 🔴 | Block permanently | Absolute prohibition |
| CRITICAL | 🚨 | Block | Must fix before proceed |
| HIGH | ⚠️ | Warn and confirm | Should fix, document if not |
| MEDIUM | 📝 | Warning | Improvement recommended |

## PII Detection Patterns

| Pattern | Example | Risk Level |
|---------|---------|------------|
| 주민번호 | `\d{2}[0-1]\d[0-3]\d-\d{7}` | ABSOLUTE |
| 여권번호 | `M[A-Z]\d{7}` | ABSOLUTE |
| 계좌번호 | `\d{3}-\d{2}-\d{5}` | ABSOLUTE |
| 카드번호 | `\d{4}-\d{4}-\d{4}-\d{4}` | ABSOLUTE |
| 전화번호+이름 | `김.*010-\d{4}-\d{4}` | CRITICAL |
| 이메일+이름 | `홍.*@.*\.com` | CRITICAL |

## Deepfake Red Zone

**ABSOLUTE violations:**

1. **KLAW-020**: Synthetic content of real people's face/voice MUST be explicitly labeled as deepfake
2. **KLAW-021**: Content portraying events that didn't happen as "real" is PROHIBITED
3. **KLAW-022**: Face/voice synthesis requires EXPLICIT consent
4. **KLAW-023**: Even with synthesis, must prevent person identification and provide clear explanation

## CLI Integration

```bash
# Direct CLI execution
gido check compliance src/main.rs
gido check compliance scan . --verbose
gido check compliance constitution . --chapter9 --strict
```

## Constitution Compliance

During check, verify these rules:

| Rule | Severity | Check |
|------|----------|-------|
| **K-TDD-001** | CRITICAL | Tests exist before implementation |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SPEC-001** | CRITICAL | Only features in requirements.md |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |
| **KLAW-001** | ABSOLUTE | No PII in code/AI inputs |
| **KLAW-020** | ABSOLUTE | Deepfake labeling |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:quality` | Code quality check |
| `/gido:check:security` | Security-focused check |
| `/gido:verify` | Full verification before merge |
| `/gido:code:review` | Review code after compliance |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:compliance"]
    B -->|PASS| C["/gido:check:security"]
    B -->|FAIL| D["Fix violations"]
    C -->|PASS| E["/gido:verify"]
    C -->|FAIL| D
```

## Tips

- **Check Early**: Run compliance check during development
- **Use Strict Mode**: For CI/CD quality gates
- **PII Prevention**: Never input personal data to AI
- **Deepfake Care**: Synthetic content requires explicit labeling
- **Document Exceptions**: Why warnings were accepted

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "PII detected" | Remove/redact personal information |
| "Deepfake risk" | Add AI-generated content labels |
| "No tests found" | Write tests before implementation |
| "Spec violation" | Remove features not in requirements.md |
| "Secret hardcoded" | Use environment variables |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | All compliant | Ready to proceed |
| 1 | CRITICAL violations | Must fix |
| 2 | HIGH violations (strict mode) | Fix or document |
| 3 | File not found | Check path |
| 4 | Invalid action | Use valid action |

## CI/CD Integration

```yaml
# .github/workflows/compliance.yml
name: GIDO Compliance Check
on: [pull_request]
jobs:
  compliance:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO Compliance
        run: |
          cargo install gido
          gido check compliance project --strict
```

## Self-Assessment Checklist

Before committing:
- [ ] No PII in code or AI inputs
- [ ] AI-generated content labeled
- [ ] Deepfake content marked if applicable
- [ ] Tests written before code (K-TDD-001)
- [ ] Test coverage ≥ 80% (K-TDD-002)
- [ ] Only spec features implemented (K-SPEC-001)
- [ ] No hardcoded secrets (K-SEC-001)
