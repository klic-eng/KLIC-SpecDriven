---
name: gido:chobo
description: 비개발자(PM, 기획자)를 위한 간소화된 PDCA 스펙 워크플로우 사용 시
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

비개발자(PM, 기획자)를 위한 간소화된 PDCA 스펙 워크플로우입니다. 복잡한 EARS + RFC 2119 대신 5개 파일 구조를 사용하여 누구나 쉽게 스펙을 작성할 수 있습니다.

**핵심 원칙**: 비개발자를 위한 간단한 스펙. Chobo → 변환 → GIDO로 개발자에게 인계.

## Chobo vs GIDO

| Aspect | Chobo | GIDO |
|--------|-------|------|
| **대상** | PM, 기획자, 비개발자 | 개발자 |
| **형식** | PDCA 5파일 구조 | EARS + RFC 2119 |
| **복잡도** | 간단, 대화형 | 엄격, 공식적 |
| **용도** | 초기 스펙, 빠른 시작 | 구현, TDD |
| **워크플로우** | 계획 → 설계 → 점검 → 행동 → 보고 | 스펙 → 검증 → 계획 → 구현 |

```
Chobo (PM)  →  Convert  →  GIDO (Developer)
    ↓                             ↓
  간소화                      엄격함
  빠른시작                    TDD 개발
```

## When to Use

**사용 시점:**
- PM, 기획자 등 비개발자인 경우
- 빠르게 스펙을 작성해야 할 때
- 간단한 대화 형식의 스펙을 선호할 때
- 새로운 기능 개념을 시작할 때
- 개발자에게 인계해야 할 때

**사용하지 않을 때:**
- 개발자로서 TDD를 수행할 때 (`/gido:spec` 사용)
- 정형 요구사항이 필요할 때 (`/gido:spec` 사용)
- 코드를 구현할 때 (`/gido:tdd` 사용)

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
| requirements.md | Plan | 요구사항 정의 | 무엇을 구축할 것인가? 왜? 누구를 위한가? |
| design.md | Design | 솔루션 설계 | 어떻게 작동할 것인가? 어떻게 생겼는가? |
| tasks.md | Check | 작업 분해 | 무엇을 해야 하는가? 누가 언제? |
| acceptance.md | Act | 수용 기준 | 완료된 것을 아는 방법? 성공 메트릭? |
| report.md | Report | 최종 보고 | 무엇을 배웠는가? 다음 단계? |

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

### 1단계: 계획 (requirements.md)

**무엇을 구축할 것인가요?**

- 목표와 목적 정의
- 사용자 요구 식별
- 프로젝트 범위 설정
- 성공 기준 정의

**예시:**
```markdown
# 계획: 사용자 로그인 기능

## 목표
- 사용자가 이메일/비밀번호로 로그인할 수 있도록
- 안전한 인증 제공

## 사용자 요구
- 빠른 로그인 프로세스
- 비밀번호 재설정 옵션
- 로그인 유지 기능

## 범위
- 이메일/비밀번호 로그인만 (MVP)
- 소셜 로그인 (2단계)
- 2FA (3단계)
```

### 2단계: 설계 (design.md)

**어떻게 작동할 것인가요?**

- UI/UX 목업
- 사용자 흐름 다이어그램
- 데이터 구조
- API 엔드포인트 (해당하는 경우)

**예시:**
```markdown
# 설계: 사용자 로그인

## 화면 설계
- 로그인 폼: 이메일 입력, 비밀번호 입력, 로그인 버튼
- 링크: "비밀번호 찾기", "회원가입"

## 사용자 흐름
1. 사용자가 이메일/비밀번호 입력
2. 시스템이 자격증명 검증
3. 성공 시: 대시보드로 리디렉션
4. 실패 시: 오류 메시지 표시

## 데이터 구조
- 사용자 테이블: id, email, password_hash, created_at
```

### 3단계: 점검 (tasks.md)

**작업은 무엇인가요?**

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
