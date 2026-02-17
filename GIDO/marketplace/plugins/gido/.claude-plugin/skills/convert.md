---
name: gido:chobo:convert
description: 개발자를 위한 Chobo 스펙을 정식 GIDO 형식으로 변환 시
cli_command: gido chobo convert <spec-name> [options]
category: chobo
arguments:
  - name: spec-name
    description: Name of the Chobo spec to convert
    required: true
    type: string
  - name: --validate
    description: Validate after conversion
    required: false
    type: boolean
  - name: --output
    description: Output directory for converted spec
    required: false
    type: string
examples:
  - command: gido chobo convert user-login
    description: Convert user-login to GIDO format
  - command: gido chobo convert payment --validate
    description: Convert and validate result
related:
  - gido:chobo:validate
  - gido:spec
  - gido:spec:validate
workflows:
  - name: "Chobo to GIDO Conversion"
    steps:
      - Complete Chobo PDCA files
      - gido:chobo:validate
      - gido:chobo:convert
      - gido:spec:validate
      - Handoff to developers
---

# /gido:chobo:convert - Convert to GIDO Format

## Overview

Chobo (PDCA) 스펙을 개발자 인계용 정식 GIDO (EARS + RFC 2119) 형식으로 변환합니다. 간단한 대화형 스펙을 정형 구현 준비 요구사항으로 변환합니다.

**핵심 원칙**: PM이 Chobo 작성 → 변환 → 개발자가 GIDO로 구현. 비기술과 기술 세계의 다리.

## When to Use

**사용 시점:**
- Chobo 스펙 작성 완료 (모든 PDCA 파일 작성됨)
- 개발자에게 인계할 준비가 되었을 때
- TDD용 정형 요구사항이 필요할 때
- PM의 간단한 스펙을 개발자용 정형 스펙으로 변환할 때

**사용하지 않을 때:**
- PDCA 파일 작업 중 (먼저 완료)
- 새 스펙 생성 필요 (`/gido:spec new` 사용)
- 구현 시작 (`/gido:tdd` 사용)

## CLI Command

```bash
gido chobo convert <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name of the Chobo spec to convert |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--validate` | flag | Validate converted GIDO spec | true |
| `--output` | string | Output directory | `.gido/specs/` |
| `--keep-original` | flag | Keep original Chobo spec | true |

## Conversion Mapping

### File Transformations

```
Chobo (PDCA)                →   GIDO (EARS + RFC 2119)
─────────────────────────────────────────────────────────
requirements.md (Plan)      →   requirements.md (EARS format)
design.md (Design)          →   design.md (Architecture)
tasks.md (Check)            →   tasks.md (Tier-based)
acceptance.md (Act)         →   Integrated into requirements
report.md (Report)          →   status.toml
```

### Content Transformations

| Chobo 형식 | GIDO 형식 |
|--------------|-------------|
| "Users can log in with email" | (MVP) **[G-SFR-AUTH-001]** 사용자 로그인<br>WHEN 사용자가 유효한 이메일을 제출하면 THE SYSTEM SHALL 인증해야 한다 (MUST) |
| "Password should be secure" | (MVP) **[G-SFR-SEC-001]** 비밀번호 보안<br>THE SYSTEM SHALL bcrypt를 사용하여 비밀번호를 암호화해야 한다 (MUST) |
| 간단한 작업 목록 | 티어 기반 작업 (MVP/Core/Product) |
| 테스트 케이스 | G-DAR-TEST 카테고리와 함께 수용 기준 |

## Conversion Example

### Chobo Original (requirements.md)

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

## Success Criteria
- Users can log in successfully
- Login time < 5 seconds
- Error messages are helpful
```

### GIDO Converted (requirements.md)

```markdown
---
spec_id: "user-login"
version: "1.0.0"
tier: "mvp"
status: "approved"
---

# User Login Feature

## Functional Requirements (G-SFR)

### (MVP) **[G-SFR-AUTH-001]** User Authentication
WHEN user submits valid email and password,
THE SYSTEM SHALL authenticate the user and create a session (MUST).

### (MVP) **[G-SFR-AUTH-002]** Session Management
THE SYSTEM SHALL maintain user session for 7 days (MUST).
THE SYSTEM SHALL provide logout functionality (MUST).

### (MVP) **[G-SFR-AUTH-003]** Password Recovery
WHEN user requests password reset,
THE SYSTEM SHALL send reset email with secure token (SHOULD).

## Security Requirements (G-SER)

### (MVP) **[G-SER-SEC-001]** Password Encryption
THE SYSTEM SHALL encrypt all passwords using bcrypt with minimum 12 rounds (MUST).

### (MVP) **[G-SER-SEC-002]** Error Messages
THE SYSTEM SHALL NOT reveal whether email exists in login error messages (MUST).

## Performance Requirements (G-PER)

### (MVP) **[G-PER-PERF-001]** Login Response Time
THE SYSTEM SHALL complete login process within 5 seconds (MUST).

## Data Requirements (G-DAR)

### (MVP) **[G-DAR-DATA-001]** User Data Storage
THE SYSTEM SHALL store user email (unique), password hash, created_at timestamp (MUST).
```

## Usage Examples

### Basic Conversion

```bash
gido chobo convert user-login
```

**출력:**
```markdown
✅ Chobo를 GIDO 형식으로 변환 중...

📁 원본: .gido/specs/chobo/user-login/
📁 대상: .gido/specs/user-login/

### 변환된 파일:
  ✅ requirements.md → EARS + RFC 2119 형식
  ✅ design.md → 아키텍처 설계
  ✅ tasks.md → 티어 기반 작업 (MVP/Core/Product)
  ✅ acceptance.md → 요구사항에 통합
  ✅ report.md → status.toml

### Conversion Summary:
  - Functional requirements: 3
  - Security requirements: 2
  - Performance requirements: 1
  - Data requirements: 1
  - Total requirements: 7

### Next Steps:
  1. Review converted spec: .gido/specs/user-login/requirements.md
  2. Validate: gido spec validate user-login
  3. Create plan: gido spec plan user-login
  4. Implement: gido tdd user-login
```

### Convert with Validation

```bash
gido chobo convert user-login --validate
```

**Output:**
```markdown
✅ Converting Chobo to GIDO format...
✅ Validating converted spec...

### Conversion Complete:
  - Location: .gido/specs/user-login/
  - Files: 5

### Validation Results:
  ✅ EARS format: Valid
  ✅ RFC 2119 keywords: Correct
  ✅ Tier assignment: MVP
  ✅ Categories: Properly assigned
  ⚠️ Warnings: 1

### Warnings:
  1. Consider adding more edge case test cases

### Overall: ✅ Valid and ready for implementation

### Developer Handoff:
  ```bash
  # Developer can now:
  gido spec validate user-login
  gido spec plan user-login
  gido tdd user-login
  ```
```

### Convert to Custom Location

```bash
gido chobo convert user-login --output specs/
```

Creates converted spec in `specs/user-login/` directory.

## EARS Format Conversion

### Chobo Statement Types

| Chobo Format | EARS Pattern | GIDO Output |
|--------------|--------------|-------------|
| "Users can log in" | Ubiquity | **[G-SFR-XXX]** WHEN...THE SYSTEM SHALL... |
| "Must login to access" | Event-driven | **[G-SFR-XXX]** WHEN user accesses protected resource... |
| "System should be fast" | Unconstrained | **[G-PER-XXX]** THE SYSTEM SHALL respond within X seconds... |
| "Store user data" | State | **[G-DAR-XXX]** THE SYSTEM SHALL store... |

### RFC 2119 Keyword Assignment

| Chobo Intent | RFC 2119 Keyword |
|--------------|------------------|
| "Must", "Required", "Always" | MUST (Absolute requirement) |
| "Should", "Recommended" | SHOULD (Recommended) |
| "May", "Optional" | MAY (Optional) |

## Tier Assignment

Tasks are assigned to tiers based on Chobo scope:

| Chobo Scope | GIDO Tier |
|-------------|-----------|
| In Scope (MVP) | MVP (✅) |
| Phase 2 | Core (🔵) |
| Future/Phase 3 | Product (🟡) or RFP (🔴) |

### Example

**Chobo tasks.md:**
```markdown
| Task | Phase |
|------|-------|
| Email/password login | In Scope (MVP) |
| Social login | Phase 2 |
| Biometric auth | Future |
```

**GIDO tasks.md (converted):**
```markdown
## MVP Tier (Priority 1)
- [ ] Implement email/password authentication
- [ ] Add session management
- [ ] Create password reset flow

## Core Tier (Priority 2)
- [ ] Add Google OAuth integration
- [ ] Add Facebook OAuth integration

## Product Tier (Priority 3)
- [ ] Implement biometric authentication
```

## Category Assignment

Requirements are categorized by type:

| Chobo Content | GIDO Category | Prefix |
|---------------|---------------|--------|
| Features, functionality | Functional Requirements | G-SFR |
| Infrastructure, deployment | System/Deployment | G-ECR |
| Data storage, DB design | Data Requirements | G-DAR |
| APIs, UI/UX, integration | Interface Requirements | G-SIR |
| Performance, speed | Performance Requirements | G-PER |
| Security, privacy | Security Requirements | G-SER |
| Reliability, compatibility | Quality Requirements | G-QUR |
| Standards, compliance | Standards Requirements | G-STR |
| Constraints, licenses | Constraints | G-COR |
| Testing, validation | Test Requirements | G-TER |
| Schedule, risk | Management | G-PMR |
| Training, handover | Support | G-PSR |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:validate` | Validate Chobo before conversion |
| `/gido:spec` | Create formal GIDO spec directly |
| `/gido:spec:validate` | Validate converted GIDO spec |
| `/gido:spec:plan` | Create implementation plan |

## Tips

- **Validate First**: Run `gido chobo validate` before converting
- **Review Output**: Always review converted spec for accuracy
- **Keep Original**: Original Chobo spec is preserved by default
- **Test Coverage**: Acceptance criteria become test requirements

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Chobo spec not found" | Check spec exists with `gido chobo list` |
| "Conversion failed" | Ensure all PDCA files have content |
| "Validation errors" | Review and fix Chobo spec first |
| "Output directory exists" | Use `--output` or delete existing |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Conversion successful | Review and implement |
| 1 | Chobo spec not found | Check spec name |
| 2 | Conversion failed | Fix Chobo spec errors |
| 3 | Validation failed | Review validation errors |

## Before Conversion Checklist

- [ ] All PDCA files complete
- [ ] Chobo validation passes
- [ ] Acceptance criteria are testable
- [ ] Tasks have owners and due dates
- [ ] Success criteria are measurable

## After Conversion Steps

1. **Review Converted Spec**
   ```bash
   cat .gido/specs/user-login/requirements.md
   ```

2. **Validate GIDO Format**
   ```bash
   gido spec validate user-login
   ```

3. **Create Implementation Plan**
   ```bash
   gido spec plan user-login
   ```

4. **Start TDD Implementation**
   ```bash
   gido tdd user-login
   ```

## Integration with Developer Workflow

```bash
# PM creates Chobo spec
gido chobo new user-login
# (PM fills in PDCA files)

# PM validates and converts
gido chobo validate user-login
gido chobo convert user-login

# Developer takes over
gido spec validate user-login  # Validate GIDO format
gido spec plan user-login       # Create implementation plan
gido tdd user-login             # TDD implementation
```

## Conversion Quality

### Good Conversion Candidates

- ✅ Clear, specific goals
- ✅ Well-defined acceptance criteria
- ✅ Measurable success criteria
- ✅ Complete task breakdown

### Poor Conversion Candidates

- ❌ Vague requirements
- ❌ Missing acceptance criteria
- ❌ Untestable criteria
- ❌ Incomplete PDCA files

**Fix**: Complete Chobo spec before conversion.

## Comparison: Chobo vs GIDO

| Aspect | Chobo | GIDO |
|--------|-------|------|
| **Target Audience** | PMs, Planners | Developers |
| **Format** | Conversational | Formal (EARS + RFC 2119) |
| **Complexity** | Simple | Strict |
| **Requirements** | Goals, needs | WHEN...THE SYSTEM SHALL... |
| **Tasks** | Simple list | Tier-based (MVP/Core/Product) |
| **Testing** | Test cases | G-TER requirements |
| **Use Case** | Initial spec | Implementation, TDD |

Both formats serve different purposes:
- **Chobo**: Quick, accessible spec creation for non-developers
- **GIDO**: Formal, implementable requirements for developers with TDD
