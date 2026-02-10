---
name: gido:chobo:validate
description: Use when validating Chobo spec completeness and quality
cli_command: gido chobo validate <spec-name> [options]
category: chobo
arguments:
  - name: spec-name
    description: Name of the spec to validate
    required: true
    type: string
  - name: --strict
    description: Enable strict validation mode
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix safe issues
    required: false
    type: boolean
examples:
  - command: gido chobo validate user-login
    description: Validate user-login spec
  - command: gido chobo validate payment --strict
    description: Strict validation
  - command: gido chobo validate dashboard --fix
    description: Validate and auto-fix issues
related:
  - gido:chobo:status
  - gido:chobo:next
  - gido:chobo:convert
workflows:
  - name: "Chobo Validation Workflow"
    steps:
      - Complete PDCA files
      - gido:chobo:validate
      - Fix any issues
      - gido:chobo:convert
---

# /gido:chobo:validate - Validate Spec

## Overview

Validates Chobo spec for completeness, quality, and consistency. Checks all PDCA files for required sections and content.

**Core principle**: Quality specs = better implementations. Catch issues before converting to GIDO.

## When to Use

**Use when:**
- Completing all PDCA files
- Preparing for developer handoff
- Before converting to GIDO
- Quality assurance check

**Don't use when:**
- Still working on PDCA files (complete them first)
- Need PDCA guidance (use `/gido:chobo:guide` instead)

## CLI Command

```bash
gido chobo validate <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name of the spec to validate |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--strict` | flag | Enable strict validation (all sections required) | false |
| `--fix` | flag | Auto-fix safe issues (formatting, structure) | false |
| `--format` | string | Output: text, json, markdown | text |

## Validation Categories

### 1. File Existence (Required)

Checks all 5 PDCA files exist:

| File | Phase | Required |
|------|-------|----------|
| requirements.md | Plan | ✅ Yes |
| design.md | Design | ✅ Yes |
| tasks.md | Check | ✅ Yes |
| acceptance.md | Act | ✅ Yes |
| report.md | Report | ⚠️ Optional (can be empty until completion) |

### 2. Content Completeness

Checks each file has required sections:

| File | Required Sections |
|------|-------------------|
| requirements.md | Goals, User Needs, Scope |
| design.md | Screen Design, User Flow, Data Structure |
| tasks.md | Task Table (Task, Owner, Status) |
| acceptance.md | Must Have criteria, Test Cases |
| report.md | Results Summary (optional until completion) |

### 3. Quality Checks

- Clarity: Content is clear and specific
- Completeness: All required sections filled
- Consistency: PDCA phases align
- Testability: Acceptance criteria can be tested

### 4. Consistency Checks

- Scope in requirements matches tasks
- Acceptance criteria align with goals
- Tasks cover all design elements

## Usage Examples

### Basic Validation

```bash
gido chobo validate user-login
```

**Output:**
```markdown
## Validation Results: user-login

### File Validation ✅

| File | Phase | Status | Issues |
|------|-------|--------|--------|
| requirements.md | Plan | ✅ Valid | - |
| design.md | Design | ✅ Valid | - |
| tasks.md | Check | ⚠️ Warning | 2 warnings |
| acceptance.md | Act | ✅ Valid | - |
| report.md | Report | ⬜ Incomplete | Expected (not yet implemented) |

### Quality Score: 85/100

### Warnings
1. **tasks.md**: 2 tasks without owners
   - Tasks: "Add form validation", "Write unit tests"
   - Recommendation: Assign owners to all tasks

2. **tasks.md**: 3 tasks without due dates
   - Tasks: "Add form validation", "Write unit tests", "Security review"
   - Recommendation: Set due dates for better tracking

### Overall Result: ⚠️ Valid with Warnings

### Recommendations
1. Assign owners to all tasks in tasks.md
2. Set due dates for better tracking
3. Consider adding more edge cases to acceptance.md

### Next Steps
Fix warnings or continue to conversion:
```bash
gido chobo convert user-login
```
```

### Strict Validation

```bash
gido chobo validate user-login --strict
```

**Output:**
```markdown
## Validation Results: user-login (Strict Mode)

### File Validation

| File | Phase | Status | Issues |
|------|-------|--------|--------|
| requirements.md | Plan | ❌ Failed | 1 error |
| design.md | Design | ✅ Valid | - |
| tasks.md | Check | ❌ Failed | 3 errors |
| acceptance.md | Act | ⚠️ Warning | 2 warnings |
| report.md | Report | ❌ Failed | Incomplete (strict mode requires complete) |

### Quality Score: 65/100

### Errors (Critical)
1. **requirements.md**: Missing "Success Criteria" section
   - Impact: Cannot measure success
   - Fix: Add success criteria to requirements.md

2. **tasks.md**: 2 tasks without owners
   - Impact: No responsibility assigned
   - Fix: Assign owners to all tasks

3. **tasks.md**: 3 tasks without due dates
   - Impact: Cannot track timeline
   - Fix: Set due dates for all tasks

4. **report.md**: Not complete
   - Impact: Cannot validate complete PDCA cycle
   - Fix: Complete report.md after implementation

### Warnings
1. **acceptance.md**: Only 3 test cases (recommend 5+)
2. **acceptance.md**: No performance metrics defined

### Overall Result: ❌ Validation Failed

Fix errors before conversion to GIDO.
```

### Auto-Fix Issues

```bash
gido chobo validate user-login --fix
```

**Output:**
```markdown
## Validation Results: user-login (Auto-Fix Mode)

### Scanning for Issues...

Found 4 fixable issues.

### Auto-Fixing
1. ✅ Fixed: Added missing section headers to requirements.md
2. ✅ Fixed: Formatted task table in tasks.md
3. ✅ Fixed: Added acceptance criteria template to acceptance.md
4. ✅ Fixed: Standardized formatting in design.md

### Remaining Issues (Manual Fix Required)
1. **tasks.md**: 2 tasks without owners
   - Cannot auto-fix: Need to assign specific people

2. **tasks.md**: 3 tasks without due dates
   - Cannot auto-fix: Need to set specific dates

### Result: ⚠️ Partially Fixed

Files updated: 4/6
Manual fixes needed: 2 issues

### Next Steps
1. Assign task owners
2. Set task due dates
3. Re-run validation: `gido chobo validate user-login`
```

### JSON Format

```bash
gido chobo validate user-login --format json
```

**Output:**
```json
{
  "spec_name": "user-login",
  "overall_status": "valid_with_warnings",
  "quality_score": 85,
  "validation_timestamp": "2026-02-09T16:30:00Z",
  "files": {
    "requirements.md": {
      "status": "valid",
      "completeness": 100,
      "sections": ["Goals", "User Needs", "Scope", "Success Criteria"],
      "issues": []
    },
    "design.md": {
      "status": "valid",
      "completeness": 100,
      "sections": ["Screen Design", "User Flow", "Data Structure", "Edge Cases"],
      "issues": []
    },
    "tasks.md": {
      "status": "warning",
      "completeness": 80,
      "sections": ["Task Table"],
      "issues": [
        {
          "severity": "warning",
          "message": "2 tasks without owners",
          "tasks": ["Add form validation", "Write unit tests"]
        },
        {
          "severity": "warning",
          "message": "3 tasks without due dates"
        }
      ]
    },
    "acceptance.md": {
      "status": "valid",
      "completeness": 100,
      "sections": ["Must Have", "Test Cases", "Success Metrics"],
      "issues": []
    },
    "report.md": {
      "status": "incomplete",
      "completeness": 0,
      "sections": [],
      "issues": [
        {
          "severity": "info",
          "message": "Report not yet written (expected before completion)"
        }
      ]
    }
  },
  "recommendations": [
    "Assign owners to all tasks",
    "Set due dates for better tracking",
    "Consider adding more edge cases to acceptance.md"
  ],
  "can_convert": true
}
```

## Validation Levels

| Level | Mode | Fail Conditions |
|-------|------|-----------------|
| Basic | Default | Missing files, critical errors |
| Strict | `--strict` | Missing sections, incomplete content, any warnings |

## Quality Score

```
Quality Score = (Completeness × 0.4) + (Consistency × 0.3) + (Testability × 0.3)

Score Ranges:
- 90-100: Excellent ✅
- 70-89: Good ⚠️
- 50-69: Fair ⚠️
- 0-49: Poor ❌
```

## Common Issues

### File-Level Issues

| Issue | Severity | Fix |
|-------|----------|-----|
| File missing | Critical | Create file |
| File empty | Critical | Add content |
| Missing section | High | Add required section |
| Poor formatting | Medium | Use `--fix` to auto-format |

### Content Issues

| Issue | Severity | Fix |
|-------|----------|-----|
| Vague goals | High | Make goals specific and measurable |
| No success criteria | High | Add measurable success criteria |
| Tasks without owners | Medium | Assign responsible people |
| No due dates | Medium | Set realistic due dates |
| Untestable acceptance | High | Make acceptance criteria binary (pass/fail) |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:status` | Check spec progress |
| `/gido:chobo:next` | Get next steps |
| `/gido:chobo:convert` | Convert to GIDO format |

## Tips

- **Validate Early**: Run validation after completing each phase
- **Use Auto-Fix**: Let GIDO fix formatting and structure issues
- **Strict Mode**: Use `--strict` before converting to GIDO
- **Review Warnings**: Even valid specs may have improvement suggestions

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "File not found" | Check spec name with `gido chobo list` |
| "Cannot auto-fix" | Some issues need manual intervention |
| "Validation failed" | Review errors and fix manually |
| "Low quality score" | Add missing sections and content |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Valid | Can convert to GIDO |
| 1 | Validation failed | Fix errors before conversion |
| 2 | Spec not found | Check spec name |
| 3 | Critical error | Manual fix required |

## Validation Checklist

### Before Running Validation

- [ ] All 5 PDCA files created
- [ ] Each file has content
- [ ] Saved all changes

### Before Converting to GIDO

- [ ] Validation passes (no errors)
- [ ] Quality score > 70
- [ ] All warnings reviewed
- [ ] Consistency checks pass

## Pre-Conversion Checklist

```bash
# Run strict validation before conversion
gido chobo validate user-login --strict

# If valid, convert to GIDO
gido chobo convert user-login
```

## Integration Examples

### CI/CD Validation

```bash
# Validate before allowing conversion
gido chobo validate $SPEC_NAME --strict --format json
STATUS=$(gido chobo validate $SPEC_NAME --strict --format json | jq -r '.overall_status')

if [ "$STATUS" != "valid" ]; then
  echo "Validation failed: $STATUS"
  exit 1
fi

echo "Validation passed, proceeding with conversion"
gido chobo convert $SPEC_NAME
```

### Batch Validation

```bash
# Validate all Chobo specs
for spec in $(gido chobo list --format json | jq -r '.[].name'); do
  echo "Validating: $spec"
  gido chobo validate $spec --strict
done
```
