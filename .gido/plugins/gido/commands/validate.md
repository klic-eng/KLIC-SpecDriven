---
name: gido:validate
description: Use when validating spec format (EARS + RFC 2119 compliance)
cli_command: gido validate [feature] [options]
category: check
arguments:
  - name: feature
    description: Spec name to validate (validates all if omitted)
    required: false
    type: string
  - name: --all
    description: Validate all specs
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings treated as errors)
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix common issues
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido validate user-auth
    description: Validate user-auth spec
  - command: gido validate --all --strict
    description: Validate all specs in strict mode
  - command: gido validate user-auth --fix
    description: Validate and auto-fix issues
related:
  - gido:check:spec
  - gido:spec
  - gido:quality:report
workflows:
  - name: "Validation Workflow"
    steps:
      - Write spec
      - gido:validate
      - Fix issues
      - gido:check:spec
---

# /gido:validate - Spec Validation

## Overview

Validate spec documents for EARS + RFC 2119 format compliance. Ensures requirements are well-formed, testable, and unambiguous.

**Core principle**: Quality starts with specs. Invalid specs produce invalid code.

## When to Use

**Use when:**
- After writing or editing specs
- Before implementation
- During spec review
- Pre-commit validation
- Quality gate checks

**Don't use when:**
- Quick format check (use `gido check spec` instead)
- Full quality assessment (use `gido quality:report` instead)

## CLI Command

```bash
gido validate [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Spec name to validate (validates all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--all` | flag | Validate all specs | false |
| `--strict` | flag | Treat warnings as errors | false |
| `--fix` | flag | Auto-fix common issues | false |
| `--format` | string | Output: text, json, markdown | text |
| `--verbose` | flag | Detailed validation output | false |

## Validation Categories

### 1. EARS Format Validation

Checks for proper EARS (Easy Approach to Requirements Syntax) format:

| Check | Description | Example |
|-------|-------------|---------|
| WHEN clause | Condition/event specified | `WHEN user submits credentials` |
| THE SYSTEM SHALL | Proper subject phrase | `THE SYSTEM SHALL authenticate` |
| RFC 2119 keyword | MUST/SHOULD/MAY present | `(MUST)` |
| Verb form | Base verb used | `authenticate` not `authenticating` |

**Valid:**
```markdown
✅ WHEN user submits valid credentials THE SYSTEM SHALL authenticate (MUST)
```

**Invalid:**
```markdown
❌ User authentication should be implemented
❌ WHEN login, auth happens
❌ THE SYSTEM SHOULD authenticate properly
```

### 2. RFC 2119 Validation

Checks for proper RFC 2119 keyword usage:

| Keyword | Meaning | Usage |
|---------|---------|-------|
| MUST/SHALL | Absolute requirement | No exceptions allowed |
| SHOULD | Strongly recommended | Valid reasons to skip |
| MAY | Optional | Optional feature |

**Rules:**
- Keywords MUST be uppercase
- One keyword per requirement
- Keyword MUST be at the end in parentheses
- No mixed keywords (MUST/SHOULD)

### 3. Completeness Validation

Ensures requirements are complete and testable:

| Check | Description |
|-------|-------------|
| Unique ID | Every requirement has unique ID |
| Testability | Requirement can be tested |
| No ambiguity | No vague terms ("fast", "properly") |
| Verification | Acceptance criteria specified |

**Ambiguity Detection:**
```
❌ "빠르게 응답해야 한다" → "Must respond quickly"
✅ "100ms 이내에 응답해야 한다" → "Must respond within 100ms"

❌ "적절한 에러 처리" → "Proper error handling"
✅ "400 Bad Request와 에러 메시지 반환" → "Return 400 Bad Request with error message"
```

### 4. Consistency Validation

Checks for internal consistency:

| Check | Description |
|-------|-------------|
| No conflicts | Requirements don't contradict |
| Terminology | Consistent term usage |
| ID format | Consistent ID scheme (G-XXX-YYY-ZZZ) |
| Tier consistency | Tier matches priority |

## Usage Examples

### Validate Single Spec

```bash
gido validate user-auth
```

**Output:**
```markdown
## Spec Validation: user-auth

### Format Validation
✅ EARS Format: 8/8 requirements compliant
✅ RFC 2119: 8/8 keywords correct

### Quality Validation
✅ Completeness: PASS
⚠️ Ambiguity: 1 issue found
  - AUTH-003: "빠르게" → Replace with specific time

### Consistency Validation
✅ No conflicts detected
✅ Terminology consistent
✅ ID format correct

### Detailed Results
| ID | EARS | RFC | Testable | Status |
|----|------|-----|----------|--------|
| G-SFR-AUTH-001 | ✅ | ✅ | ✅ | PASS |
| G-SFR-AUTH-002 | ✅ | ✅ | ✅ | PASS |
| G-SFR-AUTH-003 | ✅ | ✅ | ⚠️ | REVIEW |

### Overall Score: 95/100
```

### Validate All Specs

```bash
gido validate --all
```

Validates all specs in `.gido/specs/`.

### Strict Mode

```bash
gido validate user-auth --strict
```

Treats warnings as errors. Non-zero exit if any issues.

### Auto-Fix Mode

```bash
gido validate user-auth --fix
```

Automatically fixes common issues:
- Lowercase keywords → Uppercase
- Missing parentheses → Added
- Common ambiguities → Flagged for review

### JSON Output

```bash
gido validate user-auth --format json
```

**Output:**
```json
{
  "spec": "user-auth",
  "valid": false,
  "score": 95,
  "issues": [
    {
      "id": "AUTH-003",
      "severity": "warning",
      "category": "ambiguity",
      "message": "Ambiguous term: '빠르게'",
      "suggestion": "Use specific time: '100ms 이내에'"
    }
  ],
  "summary": {
    "ears_compliance": "100%",
    "rfc_compliance": "100%",
    "completeness": "PASS",
    "consistency": "PASS"
  }
}
```

## Validation Rules

### EARS Patterns

| Pattern | Structure | Example |
|---------|-----------|---------|
| Ubiquity | THE SYSTEM SHALL [behavior] (MUST) | System-wide requirement |
| Event-driven | WHEN [event] THE SYSTEM SHALL [behavior] (MUST) | Response to event |
| State-driven | WHILE [state] THE SYSTEM SHALL [behavior] (MUST) | Continuous behavior |
| Optional | WHERE [condition] THE SYSTEM MAY [behavior] (MAY) | Conditional feature |

### Common Issues

| Issue | Pattern | Fix |
|-------|---------|-----|
| Missing WHEN | `User login` | `WHEN user logs in THE SYSTEM SHALL...` |
| Wrong keyword | `should` | `SHOULD` (uppercase) |
| Ambiguous | "fast" | Specific metric |
| Multiple keywords | "MUST AND SHOULD" | Choose one |
| Missing parentheses | `THE SYSTEM SHALL do MUST` | `THE SYSTEM SHALL do (MUST)` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | All specs valid | Proceed with implementation |
| 1 | Validation failed | Fix issues |
| 2 | Spec not found | Check spec name |
| 3 | Parse error | Fix spec syntax |
| 4 | Strict mode failed | Fix all warnings |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:check:spec` | Comprehensive spec check |
| `/gido:spec` | Edit spec |
| `/gido:quality:report` | Full quality report |

## Tips

- **Run Early**: Validate after writing each spec
- **Use Strict**: `--strict` for quality gates
- **Auto-Fix First**: Use `--fix` for quick fixes
- **Review Output**: Check detailed results for issues
- **Fix Ambiguity**: Replace vague terms with metrics

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Parse error" | Check YAML frontmatter and markdown syntax |
| "Invalid ID format" | Use G-XXX-YYY-ZZZ format |
| "Ambiguous term" | Replace with specific metric |
| "Conflicting requirements" | Review requirements for contradictions |

## Validation Workflow

```
Write Spec → gido validate → Issues? → Fix → gido validate → Valid
                                     ↓
                               gido check spec
```

## Best Practices

### 1. Write Valid Requirements

```markdown
✅ **[G-SFR-AUTH-001]** MVP
WHEN user submits valid email and password
THE SYSTEM SHALL authenticate and return JWT token (MUST)

❌ **[G-SFR-AUTH-001]** MVP
User login with JWT
```

### 2. Use Specific Metrics

```markdown
✅ THE SYSTEM SHALL respond within 100ms (MUST)
❌ THE SYSTEM SHALL respond quickly (MUST)
```

### 3. One Keyword Per Requirement

```markdown
✅ THE SYSTEM SHALL authenticate users (MUST)
❌ THE SYSTEM SHALL authenticate users (MUST/SHOULD)
```

### 4. Testable Requirements

```markdown
✅ WHEN input is invalid THE SYSTEM SHALL return 400 error (MUST)
❌ THE SYSTEM SHALL handle errors gracefully (SHOULD)
```

## Auto-Fixable Issues

The `--fix` option can automatically fix:

| Issue | Auto-Fix |
|-------|----------|
| Lowercase keywords | ✅ Convert to uppercase |
| Missing parentheses | ✅ Add around keyword |
| Extra whitespace | ✅ Trim |
| Common typos | ✅ Correct |

**Not auto-fixed** (requires manual review):
- Ambiguous terms
- Conflicting requirements
- Testability issues
- Missing acceptance criteria
