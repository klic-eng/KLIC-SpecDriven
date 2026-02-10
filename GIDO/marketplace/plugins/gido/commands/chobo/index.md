---
name: gido:chobo
description: Use when non-developers (PMs, planners) need simplified PDCA spec workflow
cli_command: gido chobo <subcommand> [args]
category: chobo
arguments:
  - name: subcommand
    description: Chobo subcommand (new, list, status, guide, next, validate, convert, archive)
    required: true
    type: string
  - name: args
    description: Subcommand-specific arguments
    required: false
    type: string
examples:
  - command: gido chobo new user-login
    description: Create new Chobo spec
  - command: gido chobo status user-login
    description: Check spec progress
  - command: gido chobo convert user-login
    description: Convert to GIDO format
related:
  - gido:spec
  - gido:validate
  - gido:plan
workflows:
  - name: "Chobo Workflow for PMs"
    steps:
      - gido:chobo new
      - Write PDCA files
      - gido:chobo validate
      - gido:chobo convert
      - gido:spec (developer handoff)
---

# /gido:chobo - PDCA Simplified Spec Workflow

## Overview

Chobo (초보) is a simplified PDCA-based spec workflow for non-developers (PMs, planners). It uses 5-file structure instead of formal EARS + RFC 2119 notation, making specs accessible to everyone.

**Core principle**: Simple specs for non-developers. Chobo → Convert → GIDO for developer handoff.

## Chobo vs GIDO

| Aspect | Chobo | GIDO |
|--------|-------|------|
| **Target** | PMs, Planners, Non-developers | Developers |
| **Format** | PDCA 5-file structure | EARS + RFC 2119 |
| **Complexity** | Simple, conversational | Formal, strict |
| **Use Case** | Initial spec, quick start | Implementation, TDD |
| **Workflow** | Plan → Design → Check → Act → Report | Spec → Validate → Plan → Implement |

```
Chobo (PM)  →  Convert  →  GIDO (Developer)
    ↓                             ↓
  간소화                      엄격함
  빠른시작                    TDD 개발
```

## When to Use

**Use when:**
- You're a PM or planner (not a developer)
- You need to create specs quickly
- You prefer simple, conversational format
- You're starting a new feature concept
- You need to hand off to developers

**Don't use when:**
- You're a developer doing TDD (use `/gido:spec` instead)
- You need formal requirements (use `/gido:spec` instead)
- You're implementing code (use `/gido:tdd` instead)

## CLI Command

```bash
gido chobo <subcommand> [args]
```

## PDCA 5-File Structure

```
.gido/specs/chobo/{spec-name}/
├── requirements.md   # (P)lan - What are we building?
├── design.md         # (D)esign - How will it work?
├── tasks.md          # (C)heck - What are the tasks?
├── acceptance.md     # (A)ct - How do we verify?
└── report.md         # Final Report - What did we learn?
```

### File Descriptions

| File | Phase | Purpose | Questions to Answer |
|------|-------|---------|---------------------|
| requirements.md | Plan | Define requirements | What are we building? Why? Who is it for? |
| design.md | Design | Design solution | How will it work? What does it look like? |
| tasks.md | Check | Task breakdown | What needs to be done? Who does it? When? |
| acceptance.md | Act | Acceptance criteria | How do we know it's done? What are success metrics? |
| report.md | Report | Final report | What did we learn? What's next? |

## Subcommands

### Spec Management

| Subcommand | Description |
|------------|-------------|
| `new` | Create new Chobo spec (5 files) |
| `list` | List all Chobo specs |
| `status` | Check spec status and progress |
| `validate` | Validate spec completeness |

### Workflow

| Subcommand | Description |
|------------|-------------|
| `guide` | PDCA methodology guide |
| `next` | Show next steps in PDCA cycle |

### Completion

| Subcommand | Description |
|------------|-------------|
| `archive` | Archive completed spec |
| `convert` | Convert Chobo → GIDO format |

## PDCA Workflow

```
┌─────────────────────────────────────────┐
│           PDCA Cycle                     │
│                                          │
│    Plan ────────► Design                 │
│  (요구사항)      (설계)                   │
│      │              │                    │
│      │              ▼                    │
│   Report ◄──── Act ◄──── Check          │
│  (보고서)      (수용)      (작업)          │
│                                          │
└─────────────────────────────────────────┘
```

### Phase 1: Plan (requirements.md)

**What are we building?**

- Define goals and objectives
- Identify user needs
- Set project scope
- Define success criteria

**Example:**
```markdown
# Plan: User Login Feature

## Goals
- Allow users to log in with email/password
- Provide secure authentication

## User Needs
- Quick login process
- Password recovery option
- Remember me functionality

## Scope
- Email/password login only (MVP)
- Social login (Phase 2)
- 2FA (Phase 3)
```

### Phase 2: Design (design.md)

**How will it work?**

- UI/UX mockups
- User flow diagrams
- Data structures
- API endpoints (if applicable)

**Example:**
```markdown
# Design: User Login

## Screen Design
- Login form: email input, password input, login button
- Links: "Forgot password", "Sign up"

## User Flow
1. User enters email/password
2. System validates credentials
3. On success: redirect to dashboard
4. On failure: show error message

## Data Structure
- Users table: id, email, password_hash, created_at
```

### Phase 3: Check (tasks.md)

**What are the tasks?**

- Break down into actionable tasks
- Assign owners
- Set due dates
- Track progress

**Example:**
```markdown
# Tasks: User Login

| Task | Owner | Status | Due Date |
|------|-------|--------|----------|
| Design login UI | Designer | ✅ Done | 2026-02-01 |
| Create API endpoint | Developer | 🔄 In Progress | 2026-02-03 |
| Implement form validation | Developer | ⬜ Todo | 2026-02-04 |
| Write tests | QA | ⬜ Todo | 2026-02-05 |
```

### Phase 4: Act (acceptance.md)

**How do we verify?**

- Define acceptance criteria
- List test cases
- Set success metrics

**Example:**
```markdown
# Acceptance Criteria: User Login

## Must Have
- [x] Users can log in with valid email/password
- [x] Invalid credentials show error message
- [x] Password fields are masked
- [x] Form validates email format

## Test Cases
1. Valid login → redirect to dashboard
2. Invalid password → show "Invalid credentials"
3. Empty fields → show "Required field" error
4. Valid email, no user → show "User not found"

## Success Metrics
- Login success rate > 95%
- Average login time < 3 seconds
```

### Phase 5: Report (report.md)

**What did we learn?**

- Summarize results
- Document lessons learned
- Identify improvements
- Plan next steps

**Example:**
```markdown
# Report: User Login

## Results
- ✅ All acceptance criteria met
- ✅ Launched on schedule
- ⚠️ Login time: 3.5s (target: <3s)

## Lessons Learned
- Password reset needs more UX work
- Consider adding "show password" toggle
- Need better error messages for security

## Next Steps
- Optimize login performance
- Add social login (Phase 2)
- Implement 2FA (Phase 3)
```

## Basic Workflow

```bash
# 1. Create new Chobo spec
gido chobo new user-login

# 2. Write PDCA files in order
# Edit: requirements.md → design.md → tasks.md → acceptance.md

# 3. Check progress
gido chobo status user-login
gido chobo next user-login

# 4. Validate completeness
gido chobo validate user-login

# 5. Convert to GIDO (for developers)
gido chobo convert user-login

# 6. Archive when complete
gido chobo archive user-login
```

## Usage Examples

### Create New Spec

```bash
gido chobo new user-login
```

Creates 5 PDCA files in `.gido/specs/chobo/user-login/`

**Output:**
```markdown
✅ Created Chobo spec: user-login

📁 Location: .gido/specs/chobo/user-login/

📄 Files Created:
  - requirements.md (Plan) - Start here!
  - design.md (Design)
  - tasks.md (Check)
  - acceptance.md (Act)
  - report.md (Report)

📖 Next Steps:
  1. Edit requirements.md to define your goals
  2. Run: gido chobo guide plan
```

### Check Progress

```bash
gido chobo status user-login
```

Shows PDCA completion status.

**Output:**
```markdown
## Chobo Status: user-login

### PDCA Progress

| Phase | File | Status | Progress |
|-------|------|--------|----------|
| (P) Plan | requirements.md | ✅ Complete | 100% |
| (D) Design | design.md | ✅ Complete | 100% |
| (C) Check | tasks.md | 🔄 In Progress | 60% |
| (A) Act | acceptance.md | ⬜ Pending | 0% |
| Report | report.md | ⬜ Pending | 0% |

### Overall Progress: 52%

### Next Steps
Complete tasks.md:
  - [ ] Implement login form UI
  - [ ] Add form validation
  - [ ] Write unit tests
```

### Get Next Steps

```bash
gido chobo next user-login
```

Shows what to work on next.

### Convert to GIDO

```bash
gido chobo convert user-login
```

Converts Chobo format to formal GIDO spec for developers.

**Output:**
```markdown
✅ Converted to GIDO format

📁 Location: .gido/specs/user-login/

🔄 Files Converted:
  - requirements.md → EARS + RFC 2119 format
  - design.md → Architecture design
  - tasks.md → Tier-based task breakdown
  - acceptance.md → Integrated into requirements

📖 Developer Handoff:
  1. Review: gido spec validate user-login
  2. Plan: gido spec plan user-login
  3. Implement: gido tdd user-login
```

## PDCA Guide

### Plan Phase Questions

- What problem are we solving?
- Who is this for?
- What are the success criteria?
- What's out of scope?

### Design Phase Questions

- How will the solution work?
- What does it look like?
- What data do we need?
- What are the edge cases?

### Check Phase Questions

- What tasks need to be done?
- Who will do each task?
- When will they be done?
- How do we track progress?

### Act Phase Questions

- How do we know it's done?
- What are the acceptance criteria?
- How do we test it?
- What are success metrics?

### Report Phase Questions

- What were the results?
- What did we learn?
- What could be improved?
- What's next?

## Template Options

```bash
# Create with specific template
gido chobo new payment-flow --template ecommerce

# Available templates
- default - Generic 5-file structure
- feature - Feature-focused template
- bugfix - Bug fix template
- ecommerce - E-commerce feature template
- api - API endpoint template
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Create formal GIDO specs (for developers) |
| `/gido:validate` | Validate spec format and completeness |
| `/gido:plan` | Create implementation plan from spec |
| `/gido:chobo:guide` | PDCA methodology guide |

## Tips

- **Start with Plan**: Always begin with requirements.md (Plan phase)
- **Be Specific**: Clear requirements lead to better designs
- **Iterate**: PDCA is a cycle, you can always improve
- **Convert Early**: Convert to GIDO before handing to developers
- **Document**: Use report.md to capture lessons learned

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Don't know where to start" | Use `gido chobo guide plan` for Plan phase help |
| "Files are empty" | Templates created, fill in your content |
| "Can't convert" | Ensure all PDCA files have content |
| "Developer confused" | Convert to GIDO format for handoff |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Success | Continue workflow |
| 1 | Spec already exists | Use different name or delete existing |
| 2 | Invalid subcommand | Use `gido chobo --help` |
| 3 | Validation failed | Fix validation errors |

## Best Practices for PMs

### 1. Keep It Simple

```markdown
# Good: Simple requirement
Users can log in with email and password.

# Bad: Too technical
Implement OAuth 2.0 authentication with JWT tokens and bcrypt hashing.
```

### 2. Focus on Outcomes

```markdown
# Good: Outcome-focused
Login takes less than 3 seconds.

# Bad: Implementation-focused
Use Redis for session caching.
```

### 3. Be Specific About Acceptance

```markdown
# Good: Specific acceptance
- Login works on Chrome, Firefox, Safari
- Shows helpful error messages
- Password field is masked

# Bad: Vague
- Login should work well
- Good user experience
```

### 4. Document Decisions

Use report.md to explain:
- Why certain decisions were made
- What trade-offs were considered
- What would be done differently next time

## Conversion to GIDO

When converting Chobo → GIDO:

```
Chobo                          →  GIDO
─────────────────────────────────────────────────────
requirements.md (Plan)         →  requirements.md (EARS format)
design.md (Design)             →  design.md (Architecture)
tasks.md (Check)               →  tasks.md (Tier-based: MVP/Core/Product)
acceptance.md (Act)            →  Integrated into requirements
report.md (Report)             →  status.toml
```

**EARS Format Example:**

```markdown
# Chobo (Simple)
Users can log in with email and password.

# GIDO (Formal)
(MVP) **[G-SFR-AUTH-001]** User Login
- WHEN user submits valid email and password
  THE SYSTEM SHALL authenticate and create session (MUST)
```
