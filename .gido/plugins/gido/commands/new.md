---
name: gido:chobo:new
description: 비개발자를 위한 새로운 간소화 PDCA 스펙 생성 시
cli_command: gido chobo new <spec-name> [options]
category: chobo
arguments:
  - name: spec-name
    description: Name for the new spec (kebab-case recommended)
    required: true
    type: string
  - name: --template
    description: Template to use (default, feature, bugfix, ecommerce, api)
    required: false
    type: string
  - name: --description
    description: Short description of the spec
    required: false
    type: string
examples:
  - command: gido chobo new user-login
    description: Create new Chobo spec for user login
  - command: gido chobo new payment --template ecommerce
    description: Create e-commerce payment spec
  - command: gido chobo new bug-fix-404 --template bugfix
    description: Create bug fix spec
related:
  - gido:chobo:guide
  - gido:chobo:list
  - gido:chobo:status
workflows:
  - name: "Chobo Creation Workflow"
    steps:
      - gido:chobo:new
      - Edit requirements.md (Plan)
      - Edit design.md (Design)
      - Edit tasks.md (Check)
      - Edit acceptance.md (Act)
      - gido:chobo:validate
      - gido:chobo:convert (handoff to developers)
---

# /gido:chobo:new - Create New Chobo Spec

## Overview

5개 파일 PDCA 구조로 새 Chobo 스펙을 생성합니다. 기술적 복잡성 없이 스펙을 작성해야 하는 비개발자(PM, 기획자)를 위해 설계되었습니다.

**핵심 원칙**: 간단한 스펙 생성. 이름만 입력하면 작성할 5개 PDCA 파일이 준비됩니다.

## When to Use

**사용 시점:**
- 새 기능이나 프로젝트를 시작할 때
- PM, 기획자 등 비개발자인 경우
- 간단한 대화 형식의 스펙이 필요할 때
- 개발자 인계용 스펙을 작성할 때

**사용하지 않을 때:**
- 개발자로서 TDD를 수행할 때 (`/gido:spec new` 사용)
- 정형 EARS + RFC 2119 형식이 필요할 때 (`/gido:spec new` 사용)

## CLI Command

```bash
gido chobo new <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name for the spec (kebab-case recommended) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--template` | string | Template: default, feature, bugfix, ecommerce, api | default |
| `--description` | string | Short description for the spec | - |
| `--force` | flag | Overwrite existing spec | false |

## PDCA 5-File Structure

After running this command, you'll get:

```
.gido/specs/chobo/{spec-name}/
├── requirements.md   # (P)lan - What are we building?
├── design.md         # (D)esign - How will it work?
├── tasks.md          # (C)heck - What are the tasks?
├── acceptance.md     # (A)ct - How do we verify?
└── report.md         # Report - What did we learn?
```

### File Purposes

| File | Phase | Questions | Who Edits |
|------|-------|-----------|-----------|
| requirements.md | Plan | What? Why? Who for? | PM, Planner |
| design.md | Design | How? What does it look like? | Designer, PM |
| tasks.md | Check | What tasks? Who? When? | PM, Developer |
| acceptance.md | Act | How to verify? Success metrics? | QA, PM |
| report.md | Report | Results? Lessons? Next steps? | PM (after completion) |

## Templates

### 1. Default Template

Generic 5-file structure for any type of spec.

```bash
gido chobo new user-login
```

**Creates:**
```markdown
# requirements.md
## Goals
- [Define your goals here]

## User Needs
- [Who are the users? What do they need?]

## Scope
- [What's included? What's out of scope?]
```

### 2. Feature Template

For new feature development.

```bash
gido chobo new notifications --template feature
```

**Includes:**
- Feature-specific questions
- User story placeholders
- MVP vs Phase 2 sections

### 3. Bugfix Template

For bug fixes and issues.

```bash
gido chobo new bug-fix-404 --template bugfix
```

**Includes:**
- Bug description section
- Steps to reproduce
- Expected vs actual behavior
- Root cause analysis

### 4. E-commerce Template

For e-commerce features.

```bash
gido chobo new checkout --template ecommerce
```

**Includes:**
- Payment flow sections
- Cart management
- Order processing
- Customer experience

### 5. API Template

For API endpoints.

```bash
gido chobo new user-api --template api
```

**Includes:**
- Endpoint definition
- Request/response formats
- Error handling
- Authentication

## Template Variables (템플릿 변수)

Chobo templates use Korean variable names for consistency:

| 변수 (Variable) | 설명 (Description) | 예시 (Example) | 사용되는 파일 |
|-----------------|-------------------|----------------|---------------|
| `{{스펙명}}` | 스펙 식별자 (kebab-case) | `user-login` | requirements, design, tasks, acceptance |
| `{{날짜}}` | 생성/수정 날짜 (YYYY-MM-DD) | `2026-02-11` | requirements, design, tasks, acceptance, constitution |
| `{{기능명}}` | 기능 표시 이름 | `User Login` | requirements, design, tasks |
| `{{프로젝트명}}` | 프로젝트 식별자 | `my-project` | constitution |
| `{{완료일}}` | 완료 날짜 (report.md용) | `2026-03-01` | report |
| `{{작성자}}` | 작성자 이름 (report.md용) | `홍길동` | report |

### Variable Naming Convention

```yaml
# Template YAML frontmatter
---
template: chobo/requirements
version: 1.0.0
phase: plan
variables:
  - 스펙명      # Korean variable names
  - 날짜       # for consistency
  - 기능명
---

# Template body
# {{기능명}} 기획서 (Plan)

> 스펙: {{스펙명}}
> 작성일: {{날짜}}
```

### GIDO vs Chobo Variables

Both systems use the same Korean variable naming convention:

| 변수 | GIDO 템플릿 | Chobo 템플릿 |
|------|-------------|--------------|
| `{{스펙명}}` | ✅ requirements, design, tasks, steering, acceptance | ✅ requirements, design, tasks, acceptance |
| `{{날짜}}` | ✅ All templates | ✅ All templates |
| `{{기능명}}` | ✅ requirements, design, tasks, steering | ✅ requirements, design, tasks |
| `{{프로젝트명}}` | ✅ constitution | ✅ constitution |
| `{{완료일}}` | ❌ 사용 안 함 | ✅ report |
| `{{작성자}}` | ❌ 사용 안 함 | ✅ report |

## Usage Examples

### Create Basic Spec

```bash
gido chobo new user-login
```

**Output:**
```markdown
✅ Created Chobo spec: user-login

📁 Location: .gido/specs/chobo/user-login/

📄 Files Created:
  ✅ requirements.md   (Plan) - Start here!
  ✅ design.md         (Design)
  ✅ tasks.md          (Check)
  ✅ acceptance.md     (Act)
  ✅ report.md         (Report)

📖 Quick Start:
  1. Edit requirements.md to define your goals
  2. Run: gido chobo guide plan
  3. Continue with design.md

🔄 When Ready for Developers:
  gido chobo convert user-login
```

### Create with Template

```bash
gido chobo new payment-flow --template ecommerce
```

Creates spec with e-commerce-specific sections.

### Create with Description

```bash
gido chobo new user-profile --description "User profile management feature"
```

Adds description to spec metadata.

### Force Overwrite

```bash
gido chobo new user-login --force
```

Overwrites existing spec (warning: deletes previous content).

## Workflow After Creation

### Step 1: Plan (requirements.md)

```bash
gido chobo new user-login
# Edit requirements.md
```

**Fill in:**
```markdown
# Plan: User Login Feature

## Goals
- Allow users to authenticate with email/password
- Provide secure session management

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
- Biometric auth

## Success Criteria
- Users can log in successfully
- Login time < 5 seconds
- Error messages are helpful
```

### Step 2: Design (design.md)

```bash
# After completing requirements.md
# Edit design.md
```

**Fill in:**
```markdown
# Design: User Login

## Screen Design
### Login Form
- Email input field
- Password input field (masked)
- Login button
- "Forgot password?" link
- "Sign up" link

## User Flow
1. User navigates to /login
2. Enters email and password
3. Clicks login button
4. System validates credentials
5. On success: redirect to /dashboard
6. On failure: show error message

## Data Structure
```
Users: {
  id: string
  email: string (unique)
  password_hash: string
  created_at: timestamp
}
```

## Edge Cases
- User doesn't exist
- Wrong password
- Empty fields
- Invalid email format
```

### Step 3: Check (tasks.md)

```bash
# After completing design.md
# Edit tasks.md
```

**Fill in:**
```markdown
# Tasks: User Login

| Task | Owner | Priority | Status | Due Date |
|------|-------|----------|--------|----------|
| Design login UI | Designer | High | ✅ Done | 2026-02-01 |
| Implement login API | Backend Dev | High | 🔄 In Progress | 2026-02-03 |
| Implement login form | Frontend Dev | High | ⬜ Todo | 2026-02-03 |
| Add form validation | Frontend Dev | Medium | ⬜ Todo | 2026-02-04 |
| Write unit tests | QA | High | ⬜ Todo | 2026-02-04 |
| Security review | Security | High | ⬜ Todo | 2026-02-05 |
```

### Step 4: Act (acceptance.md)

```bash
# After completing tasks.md
# Edit acceptance.md
```

**Fill in:**
```markdown
# Acceptance Criteria: User Login

## Must Have (MVP)
- [x] Users can log in with valid email/password
- [x] Invalid credentials show error message
- [x] Password field is masked (••••••)
- [x] Email format is validated
- [x] Empty fields show "Required" error

## Test Cases
| Scenario | Input | Expected Result |
|----------|-------|-----------------|
| Valid login | valid@email.com + correct pass | Redirect to /dashboard |
| Wrong password | valid@email.com + wrong pass | "Invalid email or password" |
| User not found | nonexistent@email.com | "Invalid email or password" |
| Empty email | "" + password | "Email is required" |
| Invalid email | "notanemail" + password | "Invalid email format" |

## Success Metrics
- Login success rate > 95%
- Average login time < 5 seconds
- No security vulnerabilities
```

### Step 5: Validate

```bash
gido chobo validate user-login
```

### Step 6: Convert to GIDO

```bash
gido chobo convert user-login
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:guide` | PDCA methodology guide |
| `/gido:chobo:status` | Check spec progress |
| `/gido:chobo:next` | Get next steps |
| `/gido:chobo:convert` | Convert to GIDO format |

## Tips

- **Use kebab-case**: `user-login` not `UserLogin` or `user_login`
- **Start with Plan**: Fill in requirements.md first, it guides everything else
- **Be Specific**: Clear requirements lead to better implementations
- **Think About Users**: Focus on user needs in Plan phase
- **Define Scope Early**: Separate MVP from future phases

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec already exists" | Use `--force` to overwrite or choose different name |
| "Template not found" | Use `--template default` or check available templates |
| "Files are empty" | Templates created with placeholders, fill in your content |
| "Where to start?" | Use `gido chobo guide plan` for Plan phase help |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Spec created successfully | Start editing requirements.md |
| 1 | Spec already exists | Use `--force` or different name |
| 2 | Invalid spec name | Use kebab-case format |
| 3 | Template error | Use default template |

## Naming Best Practices

### Good Names ✅

```bash
gido chobo new user-login
gido chobo new payment-flow
gido chobo new bug-fix-404
gido chobo new api-endpoint
```

### Avoid ❌

```bash
# Don't use spaces
gido chobo new user login

# Don't use underscores (use kebab-case)
gido chobo new user_login

# Don't use CamelCase
gido chobo new UserLogin
```

## Template Customization

You can create custom templates in `.gido/templates/chobo/`:

```bash
.gido/templates/chobo/
├── custom.md
└── mobile-app.md
```

Then use them:

```bash
gido chobo new my-feature --template custom
```

## Next Steps

After creating a Chobo spec:

1. **Edit requirements.md** - Define what you're building
2. **Use the guide** - `gido chobo guide plan` for help
3. **Complete PDCA** - Fill in all 5 files
4. **Validate** - `gido chobo validate <name>`
5. **Convert** - `gido chobo convert <name>` for developer handoff
