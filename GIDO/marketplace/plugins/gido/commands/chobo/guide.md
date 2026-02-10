---
name: gido:chobo:guide
description: Use when learning PDCA methodology for spec writing
cli_command: gido chobo guide [phase]
category: chobo
arguments:
  - name: phase
    description: Specific PDCA phase (plan|design|check|act|report)
    required: false
    type: string
  - name: --examples
    description: Show practical examples for each phase
    required: false
    type: boolean
examples:
  - command: gido chobo guide
    description: Show complete PDCA overview
  - command: gido chobo guide plan
    description: Get help with Plan phase
  - command: gido chobo guide design --examples
    description: Get design examples
related:
  - gido:chobo:new
  - gido:chobo:next
  - gido:chobo:validate
workflows:
  - name: "PDCA Learning Workflow"
    steps:
      - gido:chobo:new
      - gido:chobo:guide plan
      - Write requirements.md
      - gido:chobo:guide design
      - Write design.md
      - Continue through all phases
---

# /gido:chobo:guide - PDCA Methodology Guide

## Overview

Interactive guide for PDCA (Plan-Do-Check-Act) methodology. Learn how to write effective specs using the 5-file Chobo structure.

**Core principle**: Learn by doing. Step-by-step guidance for each PDCA phase.

## When to Use

**Use when:**
- Starting your first Chobo spec
- Stuck on a specific PDCA phase
- Need examples and best practices
- Learning spec writing

**Don't use when:**
- You already know PDCA well
- You need quick reference (use individual command help instead)

## CLI Command

```bash
gido chobo guide [phase] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `phase` | string | No | PDCA phase: plan, design, check, act, report |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--examples` | flag | Show practical examples | false |
| `--detailed` | flag | Show detailed explanations | false |

## What is PDCA?

```
┌─────────────────────────────────────────┐
│           PDCA Cycle                     │
│                                          │
│    Plan ────────► Do (Design)            │
│   (요구사항)      (설계)                   │
│      ▲              │                    │
│      │              ▼                    │
│   Report ◄──── Act ◄──── Check          │
│  (보고서)      (수용)      (작업)          │
│                                          │
└─────────────────────────────────────────┘

    Continuously Improve
```

### Phase Meanings

| Phase | Korean | File | Purpose |
|-------|--------|------|---------|
| Plan | 계획 | requirements.md | What are we building? |
| Do (Design) | 실행/설계 | design.md | How will it work? |
| Check | 점검 | tasks.md | What needs to be done? |
| Act | 행동/수용 | acceptance.md | How do we verify? |
| Report | 보고 | report.md | What did we learn? |

## Phase Guides

### 1. Plan Phase (requirements.md)

**What are we building and why?**

```bash
gido chobo guide plan
```

**Key Questions:**
- What problem are we solving?
- Who is this for?
- What are the goals?
- What's in scope? Out of scope?
- How will we measure success?

**Example Output:**
```markdown
## Plan Phase Guide

### Purpose
Define what you're building and why it matters.

### Structure

#### 1. Goals
What do you want to achieve?
- "Allow users to log in securely"
- "Increase user engagement by 20%"

#### 2. User Needs
Who are your users? What do they need?
- Target users: customers, admins, partners
- Pain points: current login is too slow
- Desired outcome: login in < 5 seconds

#### 3. Scope
What's included? What's not?

**In Scope (MVP):**
- Email/password login
- Session management
- Password reset

**Out of Scope (Phase 2):**
- Social login (Google, Facebook)
- Two-factor authentication
- Biometric authentication

#### 4. Success Criteria
How will you know it's successful?
- 95% successful login rate
- Average login time < 5 seconds
- < 1% support tickets for login issues

### Tips
- Start with user problems, not solutions
- Be specific about scope
- Define measurable success criteria
- Think about constraints (time, budget, resources)

### Common Mistakes
- ❌ Too technical (focus on user needs)
- ❌ Vague goals (make them specific)
- ❌ No scope definition (leads to scope creep)
```

### 2. Design Phase (design.md)

**How will it work?**

```bash
gido chobo guide design
```

**Key Questions:**
- How will the solution work?
- What does it look like?
- What data do we need?
- What are the user flows?
- What are the edge cases?

**Example Output:**
```markdown
## Design Phase Guide

### Purpose
Design how the solution will work.

### Structure

#### 1. Screen Design (if applicable)
Describe each screen:
- Login form: email input, password input, login button
- Navigation: header with logo, user menu
- Layout: centered, max-width 400px

#### 2. User Flow
Step-by-step user journey:
1. User navigates to /login
2. Enters email and password
3. Clicks login button
4. System validates credentials
5. Success: redirect to /dashboard
6. Failure: show error message

#### 3. Data Structure
What data do we need?
```
Users Table:
- id: string (UUID)
- email: string (unique)
- password_hash: string (bcrypt)
- created_at: timestamp
- last_login: timestamp
```

#### 4. Edge Cases
What could go wrong?
- User doesn't exist
- Wrong password
- Empty fields
- Invalid email format
- Network timeout

### Tips
- Draw user flows (even simple diagrams help)
- Think about error cases
- Consider accessibility
- Plan for performance

### Common Mistakes
- ❌ Forgetting error cases
- ❌ Not considering edge cases
- ❌ Too complex (keep it simple)
```

### 3. Check Phase (tasks.md)

**What needs to be done?**

```bash
gido chobo guide check
```

**Key Questions:**
- What tasks need to be done?
- Who will do each task?
- When will they be done?
- What are the dependencies?

**Example Output:**
```markdown
## Check Phase Guide

### Purpose
Break down work into actionable tasks.

### Structure

| Task | Owner | Priority | Status | Due Date | Dependencies |
|------|-------|----------|--------|----------|---------------|
| Design login UI | Designer | High | ✅ Done | 2026-02-01 | - |
| Implement login API | Backend Dev | High | 🔄 In Progress | 2026-02-03 | UI design |
| Create frontend form | Frontend Dev | High | ⬜ Todo | 2026-02-03 | UI design |
| Add validation | Frontend Dev | Medium | ⬜ Todo | 2026-02-04 | Frontend form |
| Write tests | QA | High | ⬜ Todo | 2026-02-04 | API + Form |
| Security review | Security | High | ⬜ Todo | 2026-02-05 | Tests |

### Task Breakdown Tips

#### Make Tasks Specific
❌ "Implement login"
✅ "Create POST /api/auth/login endpoint"

#### Assign Ownership
Every task needs an owner
- No owner = no responsibility = not done

#### Set Due Dates
Without dates, tasks drift
- Be realistic
- Account for dependencies

#### Track Status
- ⬜ Todo (not started)
- 🔄 In Progress (actively working)
- ✅ Done (complete)
- ⚠️ Blocked (waiting on something)

### Tips
- Break down large tasks into smaller ones
- Identify dependencies early
- Update status regularly
- Celebrate completed tasks

### Common Mistakes
- ❌ Tasks too big (break them down)
- ❌ No owner assigned (who's responsible?)
- ❌ No due dates (when will it be done?)
- ❌ Forgetting dependencies (what's blocking this?)
```

### 4. Act Phase (acceptance.md)

**How do we verify it's done?**

```bash
gido chobo guide act
```

**Key Questions:**
- What are the acceptance criteria?
- How do we test it?
- What defines success?
- What are the edge cases to test?

**Example Output:**
```markdown
## Act Phase Guide

### Purpose
Define how we verify the solution is complete and working.

### Structure

#### 1. Must Have (MVP)
What absolutely must be done?
- [x] Users can log in with valid credentials
- [x] Invalid credentials show helpful error
- [x] Password field is masked
- [x] Email format is validated

#### 2. Test Cases
Specific scenarios to test:

| Scenario | Input | Expected Result |
|----------|-------|-----------------|
| Valid login | user@test.com + pass123 | Redirect to dashboard |
| Wrong password | user@test.com + wrong | "Invalid email or password" |
| User not found | no@test.com + pass123 | "Invalid email or password" |
| Empty email | "" + pass123 | "Email is required" |
| Invalid email | notanemail + pass123 | "Invalid email format" |

#### 3. Success Metrics
How do we measure success?
- Login success rate > 95%
- Average login time < 5 seconds
- Zero security vulnerabilities
- User satisfaction > 4/5

### Tips
- Make acceptance criteria binary (pass/fail)
- Test edge cases, not just happy path
- Include performance metrics
- Think about user experience

### Common Mistakes
- ❌ Vague criteria ("should work well")
- ❌ Only testing happy path
- ❌ No performance metrics
- ❌ Forgetting security testing
```

### 5. Report Phase (report.md)

**What did we learn?**

```bash
gido chobo guide report
```

**Key Questions:**
- What were the results?
- What did we learn?
- What could be improved?
- What's next?

**Example Output:**
```markdown
## Report Phase Guide

### Purpose
Document results and learnings for future reference.

### Structure

#### 1. Results Summary
What happened?
- ✅ All acceptance criteria met
- ✅ Launched on schedule (Feb 5, 2026)
- ⚠️ Login time: 4.2s (target: <5s)
- ⚠️ 3 support tickets for password reset

#### 2. Metrics
How did we perform against success criteria?
- Login success rate: 97% (target: >95%) ✅
- Average login time: 4.2s (target: <5s) ✅
- Security vulnerabilities: 0 ✅
- User satisfaction: 4.2/5 (target: >4/5) ✅

#### 3. Lessons Learned
What did we learn?
**What Went Well:**
- Clear requirements made implementation smooth
- Early design review prevented rework
- Task breakdown was accurate

**What Could Be Better:**
- Password reset needs UX improvements
- Consider adding "show password" toggle
- Error messages could be more specific

#### 4. Next Steps
What's coming next?
- Phase 2: Social login (Google, Facebook)
- Phase 3: Two-factor authentication
- Optimization: Reduce login time to <3s

### Tips
- Be honest about what didn't work
- Document metrics for comparison
- Share learnings with team
- Plan for next iteration

### Common Mistakes
- ❌ Only reporting good news
- ❌ Not documenting metrics
- ❌ No next steps (what now?)
- ❌ Forgetting lessons learned (doomed to repeat)
```

## Usage Examples

### Get Full PDCA Overview

```bash
gido chobo guide
```

Shows complete PDCA cycle overview with all phases.

### Get Specific Phase Help

```bash
gido chobo guide plan
```

Shows detailed help for Plan phase.

### Get Examples

```bash
gido chobo guide design --examples
```

Shows design phase help with practical examples.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:new` | Create new Chobo spec |
| `/gido:chobo:next` | Get next steps for your spec |
| `/gido:chobo:validate` | Validate your spec |

## Tips

- **Start with Plan**: Always begin with requirements.md (Plan phase)
- **Follow the Cycle**: Plan → Design → Check → Act → Report
- **Iterate**: PDCA is a cycle, you can always improve
- **Document Everything**: Use Report phase to capture learnings

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Don't know which phase" | Run `gido chobo guide` for overview |
| "Stuck on specific phase" | Run `gido chobo guide <phase>` for help |
| "Need examples" | Use `--examples` flag |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Guide displayed | Follow the guidance |
| 1 | Invalid phase | Use valid phase name |

## PDCA Best Practices

### 1. Be Specific

```markdown
# ❌ Vague
Users can log in.

# ✅ Specific
Users can log in with email and password in less than 5 seconds.
```

### 2. Think About Users

```markdown
# ❌ Technical
Implement JWT-based authentication with bcrypt password hashing.

# ✅ User-focused
Users can securely log in and stay logged in for 7 days.
```

### 3. Define Success

```markdown
# ❌ No metrics
Login should work well.

# ✅ Measurable
- 95% successful login rate
- <5 second average login time
- <1% support tickets
```

### 4. Plan for Errors

```markdown
# ❌ Only happy path
User logs in successfully.

# ✅ Including errors
- Valid credentials: Login success
- Invalid credentials: "Invalid email or password"
- Network error: "Connection failed, please try again"
- Server error: "Service temporarily unavailable"
```

## Quick Reference Card

Print this for quick reference:

```
PLAN (requirements.md)
- Goals: What do we want to achieve?
- User Needs: Who is it for? What do they need?
- Scope: What's in? What's out?
- Success: How do we measure success?

DESIGN (design.md)
- Screens/UI: What does it look like?
- User Flow: How does it work?
- Data: What data do we need?
- Edge Cases: What could go wrong?

CHECK (tasks.md)
- Tasks: What needs to be done?
- Owners: Who is responsible?
- Dates: When is it due?
- Status: What's the progress?

ACT (acceptance.md)
- Criteria: What must be done?
- Tests: How do we test it?
- Metrics: How do we measure success?

REPORT (report.md)
- Results: What happened?
- Metrics: How did we perform?
- Learnings: What did we learn?
- Next: What's coming next?
```
