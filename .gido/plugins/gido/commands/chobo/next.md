---
name: gido:chobo:next
description: Use when showing next steps in PDCA cycle for existing spec
cli_command: gido chobo next <spec-name>
category: chobo
arguments:
  - name: spec-name
    description: Name of the spec to check
    required: true
    type: string
  - name: --verbose
    description: Show detailed next steps with examples
    required: false
    type: boolean
examples:
  - command: gido chobo next user-login
    description: Show next steps for user-login spec
  - command: gido chobo next payment --verbose
    description: Show detailed next steps with examples
related:
  - gido:chobo:status
  - gido:chobo:guide
  - gido:chobo:validate
workflows:
  - name: "Chobo Progress Workflow"
    steps:
      - gido:chobo:new
      - Work on requirements.md
      - gido:chobo:next
      - Continue to next phase
      - Repeat until complete
---

# /gido:chobo:next - Show Next Steps

## Overview

Shows the current PDCA progress and guides you to the next step. Helps you stay on track by showing what's completed and what needs to be done next.

**Core principle**: Always know what's next. Clear guidance for continuing PDCA workflow.

## When to Use

**Use when:**
- You're working on a Chobo spec
- You've completed a phase and need to know what's next
- You want to check overall progress
- You need guidance on the next step

**Don't use when:**
- Starting a new spec (use `/gido:chobo:new` instead)
- You need detailed PDCA guide (use `/gido:chobo:guide` instead)

## CLI Command

```bash
gido chobo next <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name of the spec to check |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--verbose` | flag | Show detailed guidance with examples | false |

## PDCA Progression

```
1. Plan (requirements.md)
   ↓ Complete
2. Design (design.md)
   ↓ Complete
3. Check (tasks.md)
   ↓ Complete
4. Act (acceptance.md)
   ↓ Complete
5. Report (report.md)
   ↓ Complete
6. Archive or Convert
```

## Progress Detection

The command analyzes which PDCA files exist and their completion status:

| Phase | File | Detection | Status |
|-------|------|-----------|--------|
| Plan | requirements.md | File exists, has content | ✅ Complete / ⬜ Missing |
| Design | design.md | File exists, has content | ✅ Complete / ⬜ Missing |
| Check | tasks.md | File exists, has content | ✅ Complete / ⬜ Missing |
| Act | acceptance.md | File exists, has content | ✅ Complete / ⬜ Missing |
| Report | report.md | File exists, has content | ✅ Complete / ⬜ Missing |

## Usage Examples

### Basic Next Steps

```bash
gido chobo next user-login
```

**Output:**
```markdown
## Next Steps: user-login

### Current Progress

| Phase | File | Status | Progress |
|-------|------|--------|----------|
| (P) Plan | requirements.md | ✅ Complete | 100% |
| (D) Design | design.md | ✅ Complete | 100% |
| (C) Check | tasks.md | 🔄 In Progress | 60% |
| (A) Act | acceptance.md | ⬜ Not Started | 0% |
| Report | report.md | ⬜ Not Started | 0% |

### Overall Progress: 52%

### Next Action: Complete Check Phase

You're currently working on **tasks.md** (Check phase).

**Remaining Tasks:**
- [ ] Implement login form UI
- [ ] Add form validation logic
- [ ] Write unit tests

**Expected Completion:**
When Check phase is done: 60% → 80% overall

### After Check Phase
1. Complete acceptance.md (Act phase)
2. Complete report.md after testing
3. Validate: `gido chobo validate user-login`
4. Convert to GIDO: `gido chobo convert user-login`
```

### Verbose Mode

```bash
gido chobo next user-login --verbose
```

**Output:**
```markdown
## Next Steps: user-login (Detailed)

### Current Progress: 52% (3/5 phases complete)

### Completed Phases ✅

#### 1. Plan (requirements.md) - Complete
**Status:** All requirements defined
**Completion:** 100%

#### 2. Design (design.md) - Complete
**Status:** Design documented
**Completion:** 100%

### Current Phase 🔄

#### 3. Check (tasks.md) - In Progress
**Status:** Tasks partially defined
**Completion:** 60% (3 of 5 tasks done)

**Remaining Work:**
```markdown
| Task | Owner | Status | Due Date |
|------|-------|--------|----------|
| Implement login form | Frontend Dev | ⬜ Todo | 2026-02-03 |
| Add form validation | Frontend Dev | ⬜ Todo | 2026-02-04 |
| Write unit tests | QA | ⬜ Todo | 2026-02-04 |
```

**Guidance:**
1. Assign remaining tasks to owners
2. Set realistic due dates
3. Track status regularly
4. Update completion as tasks finish

### Next Phases ⬜

#### 4. Act (acceptance.md) - Not Started
**What to include:**
- Must Have criteria (checklist)
- Test cases (scenario → expected result)
- Success metrics (measurable goals)

**Template:**
```markdown
## Must Have (MVP)
- [ ] Users can log in with valid credentials
- [ ] Invalid credentials show error message
- [ ] Password field is masked
- [ ] Email format is validated

## Test Cases
| Scenario | Input | Expected Result |
|----------|-------|-----------------|
| Valid login | user@test.com + pass | Redirect to /dashboard |
| Wrong password | user@test.com + wrong | Show error message |

## Success Metrics
- Login success rate > 95%
- Average login time < 5 seconds
```

#### 5. Report (report.md) - Not Started
**What to include:**
- Results summary
- Metrics vs targets
- Lessons learned
- Next steps

**Note:** Complete this AFTER testing and implementation.

### Summary

**Current Phase:** Check (tasks.md)
**Next Phase:** Act (acceptance.md)
**Expected Timeline:** 2-3 days to complete Check phase

**When Check is Complete:**
```bash
gido chobo validate user-login
gido chobo convert user-login
```
```

### Different Progress States

#### Just Started (Plan Phase)

```bash
gido chobo next new-feature
```

**Output:**
```markdown
## Next Steps: new-feature

### Current Progress: 0% (Starting)

### Next Action: Start Plan Phase

You're at the beginning. Start with **requirements.md**.

**What to include:**
1. **Goals** - What do you want to achieve?
2. **User Needs** - Who is this for? What do they need?
3. **Scope** - What's in MVP? What's Phase 2?
4. **Success Criteria** - How will you measure success?

**Get Help:**
```bash
gido chobo guide plan
```

**Quick Start:**
```markdown
# Plan: New Feature

## Goals
- [Define your goals here]

## User Needs
- Target users:
- Pain points:
- Desired outcome:

## Scope
### In Scope (MVP)

### Out of Scope (Phase 2)

## Success Criteria
- Measurable criteria 1
- Measurable criteria 2
```
```

#### Almost Done (Report Phase)

```bash
gido chobo next user-login
```

**Output:**
```markdown
## Next Steps: user-login

### Current Progress: 80% (4/5 phases complete)

### Next Action: Write Report

You're almost done! Complete **report.md** to document results.

**What to include:**
1. **Results Summary** - What happened?
2. **Metrics** - How did we perform?
3. **Lessons Learned** - What did we learn?
4. **Next Steps** - What's coming next?

**After Report:**
```bash
# Validate the spec
gido chobo validate user-login

# Convert to GIDO for developers
gido chobo convert user-login

# Or archive if complete
gido chobo archive user-login
```
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:status` | Show detailed spec status |
| `/gido:chobo:guide` | Get PDCA methodology help |
| `/gido:chobo:validate` | Validate spec completeness |
| `/gido:chobo:convert` | Convert to GIDO format |

## Tips

- **Run Often**: Check `next` after completing each phase
- **Use Verbose**: Get detailed help when stuck
- **Follow the Order**: Always progress Plan → Design → Check → Act → Report
- **Update Files**: Save changes before running `next` again

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check spec name with `gido chobo list` |
| "No progress detected" | Ensure files have content (not empty) |
| "Stuck on current phase" | Use `gido chobo guide <phase>` for help |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Next steps displayed | Follow the guidance |
| 1 | Spec not found | Check spec name or create new spec |
| 2 | No files detected | Start with requirements.md |

## Progress Calculation

```
Overall Progress = (Completed Phases / 5) × 100

Phase Completion Criteria:
- Plan (requirements.md): File exists + has goals + has user needs
- Design (design.md): File exists + has screens/flows + has data structure
- Check (tasks.md): File exists + has task table
- Act (acceptance.md): File exists + has acceptance criteria
- Report (report.md): File exists + has results summary
```

## Quick Reference

### Phase Sequence

```
1. requirements.md (Plan)
   ↓ Complete
2. design.md (Design)
   ↓ Complete
3. tasks.md (Check)
   ↓ Complete
4. acceptance.md (Act)
   ↓ Complete
5. report.md (Report)
   ↓ Complete
6. Convert or Archive
```

### Status Indicators

| Symbol | Meaning |
|--------|---------|
| ✅ | Complete |
| 🔄 | In Progress |
| ⬜ | Not Started |
| ⚠️ | Blocked/Issues |
