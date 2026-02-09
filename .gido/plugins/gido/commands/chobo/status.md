---
name: gido:chobo:status
description: Use when checking detailed status and progress of existing spec
cli_command: gido chobo status <spec-name> [options]
category: chobo
arguments:
  - name: spec-name
    description: Name of the spec to check
    required: true
    type: string
  - name: --verbose
    description: Show detailed status with file contents preview
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido chobo status user-login
    description: Check status of user-login spec
  - command: gido chobo status payment --verbose
    description: Show detailed status with content preview
related:
  - gido:chobo:list
  - gido:chobo:next
  - gido:chobo:validate
workflows:
  - name: "Chobo Status Check"
    steps:
      - gido:chobo:status
      - Review progress
      - gido:chobo:next
      - Continue work
---

# /gido:chobo:status - Check Spec Status

## Overview

Shows detailed status of a specific Chobo spec including PDCA progress, file completion status, and next actions.

**Core principle**: Know where you stand. Complete visibility into spec progress at a glance.

## When to Use

**Use when:**
- Checking spec progress
- Preparing for handoff to developers
- Reviewing before validation
- Getting status report for meetings

**Don't use when:**
- Listing all specs (use `/gido:chobo:list` instead)
- Getting next steps (use `/gido:chobo:next` instead)

## CLI Command

```bash
gido chobo status <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name of the spec to check |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--verbose` | flag | Show detailed status with content preview | false |
| `--format` | string | Output: text, json, markdown | text |

## Usage Examples

### Basic Status

```bash
gido chobo status user-login
```

**Output:**
```markdown
## Chobo Status: user-login

### PDCA Progress

| Phase | File | Status | Progress | Last Modified |
|-------|------|--------|----------|---------------|
| (P) Plan | requirements.md | ✅ Complete | 100% | 2026-02-09 14:30 |
| (D) Design | design.md | ✅ Complete | 100% | 2026-02-09 15:45 |
| (C) Check | tasks.md | 🔄 In Progress | 60% | 2026-02-09 16:20 |
| (A) Act | acceptance.md | ⬜ Not Started | 0% | - |
| Report | report.md | ⬜ Not Started | 0% | - |

### Overall Progress: 52%

### File Summary
- Total Files: 5
- Complete: 2 (40%)
- In Progress: 1 (20%)
- Not Started: 2 (40%)

### Next Steps
1. Complete tasks.md (Check phase)
2. Write acceptance.md (Act phase)
3. Write report.md after testing
4. Validate: `gido chobo validate user-login`
5. Convert: `gido chobo convert user-login`
```

### Verbose Status

```bash
gido chobo status user-login --verbose
```

**Output:**
```markdown
## Chobo Status: user-login (Detailed)

### Overview
**Created:** 2026-02-09 10:00
**Last Modified:** 2026-02-09 16:20
**Overall Progress:** 52%

### PDCA Phase Details

#### 1. Plan (requirements.md) ✅ Complete
**File:** `.gido/specs/chobo/user-login/requirements.md`
**Last Modified:** 2026-02-09 14:30
**Size:** 1,234 bytes

**Content Preview:**
```markdown
# Plan: User Login Feature

## Goals
- Allow users to log in with email/password
- Provide secure authentication
- Enable session management

## User Needs
- Quick login process (< 5 seconds)
- Password recovery option
- Remember me functionality

## Scope
### In Scope (MVP)
- Email/password authentication
- Session management
- Basic error messages

### Out of Scope (Phase 2)
- Social login (Google, Facebook)
- Two-factor authentication
- Biometric authentication

## Success Criteria
- Users can log in successfully
- Login time < 5 seconds
- Error messages are helpful
```

**Completion:** All sections filled

---

#### 2. Design (design.md) ✅ Complete
**File:** `.gido/specs/chobo/user-login/design.md`
**Last Modified:** 2026-02-09 15:45
**Size:** 2,456 bytes

**Content Preview:**
```markdown
# Design: User Login

## Screen Design
- Login form: email input, password input, login button
- Links: "Forgot password?", "Sign up"

## User Flow
1. User navigates to /login
2. Enters email and password
3. Clicks login button
4. System validates credentials
5. Success: redirect to /dashboard
6. Failure: show error message

## Data Structure
Users: { id, email, password_hash, created_at }
```

**Completion:** All sections filled

---

#### 3. Check (tasks.md) 🔄 In Progress
**File:** `.gido/specs/chobo/user-login/tasks.md`
**Last Modified:** 2026-02-09 16:20
**Size:** 987 bytes

**Content Preview:**
```markdown
# Tasks: User Login

| Task | Owner | Priority | Status | Due Date |
|------|-------|----------|--------|----------|
| Design login UI | Designer | High | ✅ Done | 2026-02-01 |
| Implement login API | Backend Dev | High | ✅ Done | 2026-02-03 |
| Implement login form | Frontend Dev | High | ✅ Done | 2026-02-03 |
| Add form validation | Frontend Dev | Medium | ⬜ Todo | 2026-02-04 |
| Write unit tests | QA | High | ⬜ Todo | 2026-02-04 |
| Security review | Security | High | ⬜ Todo | 2026-02-05 |
```

**Completion:** 3 of 6 tasks done (50%)

**Remaining:**
- [ ] Add form validation
- [ ] Write unit tests
- [ ] Security review

---

#### 4. Act (acceptance.md) ⬜ Not Started
**File:** `.gido/specs/chobo/user-login/acceptance.md`
**Status:** File not created or empty

**What to include:**
- Must Have criteria (checklist)
- Test cases (scenario → expected result)
- Success metrics (measurable goals)

---

#### 5. Report (report.md) ⬜ Not Started
**File:** `.gido/specs/chobo/user-login/report.md`
**Status:** File not created or empty

**What to include:**
- Results summary
- Metrics vs targets
- Lessons learned
- Next steps

**Note:** Complete this AFTER testing and implementation.

---

### Summary

**Progress:** 52% (2 complete, 1 in progress, 2 not started)

**Immediate Next Action:**
Complete remaining tasks in tasks.md:
- [ ] Add form validation (Frontend Dev, due 2026-02-04)
- [ ] Write unit tests (QA, due 2026-02-04)
- [ ] Security review (Security, due 2026-02-05)

**For detailed help:**
```bash
gido chobo next user-login
gido chobo guide check
```
```

### JSON Format

```bash
gido chobo status user-login --format json
```

**Output:**
```json
{
  "spec_name": "user-login",
  "created_at": "2026-02-09T10:00:00Z",
  "last_modified": "2026-02-09T16:20:00Z",
  "overall_progress": 52,
  "phases": {
    "plan": {
      "file": "requirements.md",
      "status": "complete",
      "progress": 100,
      "last_modified": "2026-02-09T14:30:00Z",
      "size_bytes": 1234
    },
    "design": {
      "file": "design.md",
      "status": "complete",
      "progress": 100,
      "last_modified": "2026-02-09T15:45:00Z",
      "size_bytes": 2456
    },
    "check": {
      "file": "tasks.md",
      "status": "in_progress",
      "progress": 60,
      "last_modified": "2026-02-09T16:20:00Z",
      "size_bytes": 987
    },
    "act": {
      "file": "acceptance.md",
      "status": "not_started",
      "progress": 0,
      "last_modified": null,
      "size_bytes": 0
    },
    "report": {
      "file": "report.md",
      "status": "not_started",
      "progress": 0,
      "last_modified": null,
      "size_bytes": 0
    }
  },
  "next_steps": [
    "Complete tasks.md (Check phase)",
    "Write acceptance.md (Act phase)",
    "Write report.md after testing",
    "Validate: gido chobo validate user-login",
    "Convert: gido chobo convert user-login"
  ]
}
```

### Different Status States

#### Complete Spec

```bash
gido chobo status completed-feature
```

**Output:**
```markdown
## Chobo Status: completed-feature

### Overall Progress: 100% ✅

All PDCA phases complete!

| Phase | File | Status | Progress |
|-------|------|--------|----------|
| (P) Plan | requirements.md | ✅ Complete | 100% |
| (D) Design | design.md | ✅ Complete | 100% |
| (C) Check | tasks.md | ✅ Complete | 100% |
| (A) Act | acceptance.md | ✅ Complete | 100% |
| Report | report.md | ✅ Complete | 100% |

### Ready for Next Steps
- Validate: `gido chobo validate completed-feature`
- Convert to GIDO: `gido chobo convert completed-feature`
- Archive: `gido chobo archive completed-feature`
```

#### Just Started

```bash
gido chobo status new-feature
```

**Output:**
```markdown
## Chobo Status: new-feature

### Overall Progress: 0%

| Phase | File | Status | Progress |
|-------|------|--------|----------|
| (P) Plan | requirements.md | ⬜ Not Started | 0% |
| (D) Design | design.md | ⬜ Not Started | 0% |
| (C) Check | tasks.md | ⬜ Not Started | 0% |
| (A) Act | acceptance.md | ⬜ Not Started | 0% |
| Report | report.md | ⬜ Not Started | 0% |

### Next Action
Start with Plan phase:
```bash
gido chobo guide plan
# Edit requirements.md
```
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:list` | List all Chobo specs |
| `/gido:chobo:next` | Get next steps for your spec |
| `/gido:chobo:validate` | Validate spec completeness |

## Status Indicators

| Symbol | Status | Meaning |
|--------|--------|---------|
| ✅ | Complete | All sections filled, ready to move on |
| 🔄 | In Progress | Partially complete, continue working |
| ⬜ | Not Started | File doesn't exist or is empty |
| ⚠️ | Issues | File exists but has problems |

## Progress Calculation

```
Overall Progress = (Sum of Phase Progress) / 5

Phase Progress:
- Complete: 100%
- In Progress: 1-99% (based on content)
- Not Started: 0%
```

## Tips

- **Check Regularly**: Monitor progress to stay on track
- **Use Verbose**: Get detailed view when reviewing
- **Export Status**: Use JSON for integration with other tools
- **Compare Over Time**: Track progress changes

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check spec name with `gido chobo list` |
| "Progress not updating" | Save file before checking status |
| "File not detected" | Ensure file exists in correct location |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Status displayed | Review output |
| 1 | Spec not found | Check name or create spec |
| 2 | Invalid format | Use valid format option |
| 3 | Read error | Check file permissions |

## Integration Examples

### For Status Reports

```bash
# Generate status for meeting
gido chobo status user-login --format markdown > status-report.md

# Get all specs status
for spec in $(gido chobo list --format json | jq -r '.[].name'); do
  echo "## $spec"
  gido chobo status $spec
  echo ""
done
```

### For CI/CD Integration

```bash
# Check if spec is complete before conversion
PROGRESS=$(gido chobo status user-login --format json | jq '.overall_progress')
if [ "$PROGRESS" -eq 100 ]; then
  gido chobo convert user-login
else
  echo "Spec not complete: $PROGRESS%"
  exit 1
fi
```
