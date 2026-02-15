---
name: gido:code:create
description: 대화형 TDD 코드 생성 (스펙 → 테스트 → 구현)
cli_command: gido code create <spec>
category: code
arguments:
  - name: spec
    description: Spec name to generate code from
    required: true
    type: string
  - name: --tier
    description: Target tier (mvp|core|product|rfp)
    required: false
    type: string
  - name: --task
    description: Implement specific task only
    required: false
    type: string
  - name: --continue
    description: Continue previous implementation
    required: false
    type: boolean
examples:
  - command: gido code create user-auth
    description: Generate code for user authentication spec
  - command: gido code create payment-gateway --tier mvp
    description: Implement MVP tier only
related:
  - gido:spec
  - gido:tdd
  - gido:code:review
  - gido:verify
workflows:
  - name: "Code Generation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:code:create - Spec to Code (TDD Generation)

## Overview

Generate implementation code from spec requirements using Test-Driven Development. Converts "기도" (prayer/spec) into "아멘" (amen/code).

**Core principle**: Every line of production code has a corresponding test and requirement.

> **아멘(Amen)** = Code generation/implementation (manifestation of spec)

## When to Use

**Use when:**
- Implementing a feature from validated spec
- Converting requirements to test code
- Running TDD cycle for spec requirements
- Continuing previous implementation

**Don't use when:**
- Spec not validated yet (use `/gido:check:spec` first)
- No spec exists (use `/gido:project:init` first)
- Just need code analysis (use `/gido:code:analyze`)

## Interactive TDD Mode

**This skill is designed for interactive use in Claude Code.** The AI acts as your TDD pair programmer, guiding you through each step.

### Before Starting

AI should ask these questions:

1. **스펙 확인**: "`.gido/specs/{name}/` 스펙을 확인했습니다. {N}개의 MUST 요구사항이 있습니다. 진행할까요?"
2. **티어 확인**: "어떤 티어까지 구현할까요? (MVP/Core/Product)"
3. **작업 방식**: "어떻게 진행할까요?"
   - A) AI가 전체 구현 (자동)
   - B) 함께 단계별 진행 (대화형)
   - C) 특정 작업만 구현

### Interactive TDD Flow

**AI conducts TDD in this pattern:**

```
For each requirement:
  1. [RED] AI writes failing test → shows to user → confirms
  2. [VERIFY RED] AI runs test → confirms failure → explains why
  3. [GREEN] AI writes minimal code → shows to user → confirms
  4. [VERIFY GREEN] AI runs test → confirms pass
  5. [REFACTOR] AI improves code → runs all tests → confirms still green
  6. [NEXT] AI asks: "다음 작업 진행할까요?"
```

### AI Behavior Guidelines

**As TDD Pair Programmer, AI should:**
- ✅ Explain what test will verify before writing
- ✅ Show code changes and ask for confirmation
- ✅ Run tests and show results
- ✅ Explain why test fails (RED) or passes (GREEN)
- ✅ Suggest refactoring opportunities
- ✅ Ask before proceeding to next task
- ✅ Reference steering.md for tech stack decisions

**AI should NOT:**
- ❌ Skip RED phase (always write test first)
- ❌ Implement without showing code
- ❌ Proceed without user confirmation
- ❌ Add features not in requirements.md (K-SPEC-001)
- ❌ Hardcode secrets (K-SEC-001)

## Code Generation Patterns

### Pattern: Test First

```rust
// AI generates test BEFORE implementation
#[test]
fn test_requirement_id_description() {
    // Arrange: Setup test data
    let input = "test_input";

    // Act: Call the function
    let result = function_under_test(input);

    // Assert: Verify expected behavior
    assert_eq!(result, expected_output);
}
```

### Pattern: Minimal Implementation

```rust
// AI generates MINIMAL code to pass test
pub fn function_under_test(input: &str) -> String {
    // Just enough to pass - no more, no less
    expected_output.to_string()
}
```

### Pattern: Refactor Checklist

After GREEN, AI should check:
- [ ] Function < 50 lines?
- [ ] No deep nesting (> 4 levels)?
- [ ] Clear naming?
- [ ] No duplication?
- [ ] Error handling complete?
- [ ] All tests still pass?

## CLI Command

```bash
gido code create <spec> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | Yes | Spec name (must exist in `.gido/specs/`) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--tier` | string | Target tier (mvp, core, product, rfp) | mvp |
| `--task` | string | Implement specific task only | all tasks |
| `--continue` | flag | Continue from last position | false |

## Execution Flow

```
┌─────────────────────────────────────┐
│  1. SPEC LOAD & VALIDATION         │
│  Load .gido/specs/{spec}/requirements.md │
│  Run /gido:check:spec automatically  │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  2. TASK BREAKDOWN                  │
│  Parse MUST/SHALL requirements      │
│  Create/update tasks.md             │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  3. TDD IMPLEMENTATION              │
│  For each requirement:              │
│    - RED: Write failing test       │
│    - GREEN: Minimal implementation  │
│    - REFACTOR: Improve quality      │
└──────────────┬──────────────────────┘
               ▼
┌─────────────────────────────────────┐
│  4. VERIFICATION                    │
│  All tests pass                     │
│  Coverage ≥ 80%                     │
│  Spec requirements met              │
└─────────────────────────────────────┘
```

## Usage Examples

### Full Feature Implementation

```bash
gido code create user-auth
```

**출력:**
```markdown
## 코드 생성: user-auth

### 스펙 분석
- 발견된 요구사항: 12개 (MUST 9개, SHOULD 3개)
- 대상 티어: MVP (✅)
- 예상 작업: 8개

### 작업 분해
- [ ] 1.1 사용자 모델 (G-SFR-AUTH-001)
- [ ] 1.2 비밀번호 해싱 (G-SFR-AUTH-002)
- [ ] 1.3 JWT 생성 (G-SFR-AUTH-003)
- [ ] 2.1 로그인 API (G-SFR-API-001)
- [ ] 2.2 로그아웃 API (G-SFR-API-002)
- [ ] 3.1 토큰 검증 미들웨어 (G-SFR-SER-001)

### TDD 사이클 시작
작업: 1.1 사용자 모델
[RED] 테스트 작성 중...
[GREEN] 구현 중...
[REFACTOR] 품질 검사 중...
✅ 완료

다음: 1.2 비밀번호 해싱
```

### Tier-Specific Implementation

```bash
# MVP only (minimum viable)
gido code create user-auth --tier mvp

# Core features (first release)
gido code create user-auth --tier core

# All tiers
gido code create user-auth --tier product
```

### Single Task Implementation

```bash
gido code create user-auth --task 2.1
```

Implements only the specified task (useful for focused work).

### Continue Previous Work

```bash
gido code create --continue
```

Resumes from the last incomplete task.

## Constitution Compliance

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | Only implement features in requirements.md |
| **K-TDD-001** | CRITICAL | Write failing test before production code |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |

## TDD Process Details

### For Each Requirement

1. **Parse Requirement**
   ```markdown
   G-SFR-AUTH-001: WHEN user submits valid credentials
   THE SYSTEM SHALL issue JWT token (MUST)
   ```

2. **RED - Write Test**
   ```rust
   #[test]
   fn test_issue_jwt_on_valid_credentials() {
       let user = create_test_user();
       let response = auth::login(&user.email, &user.password);
       assert!(response.token.is_some());
       assert_eq!(response.status, StatusCode::OK);
   }
   ```

3. **Verify Test Fails**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # Expected: panic! or assertion failure
   ```

4. **GREEN - Minimal Implementation**
   ```rust
   pub fn login(email: &str, password: &str) -> Response {
       if validate(email, password) {
           Response { token: Some(jwt::generate()), status: OK }
       } else {
           Response { token: None, status: UNAUTHORIZED }
       }
   }
   ```

5. **Verify Test Passes**
   ```bash
   cargo test test_issue_jwt_on_valid_credentials
   # Expected: PASS
   ```

6. **REFACTOR - Improve**
   - Extract functions
   - Improve naming
   - Add documentation
   - Keep tests green

## Generated Files Structure

```
src/
├── models/
│   └── user.rs           # User data model
├── services/
│   └── auth.rs           # Authentication logic
├── api/
│   └── auth.rs           # API endpoints
└── middleware/
    └── auth.rs           # JWT validation

tests/
├── auth_test.rs         # Integration tests
└── models/
    └── user_test.rs     # Unit tests
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | Write/edit spec requirements |
| `/gido:check:spec` | Validate spec before implementation |
| `/gido:tdd` | Run TDD cycle manually |
| `/gido:code:review` | Review generated code |
| `/gido:verify` | Verify implementation completeness |
| `/gido:check:quality` | Check code quality |
| `/gido:analyze:gap` | Check spec vs code gap |

## Workflow Context

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:check:spec"]
    B --> C["/gido:code:create"]
    C --> D["/gido:tdd"]
    D --> E["/gido:code:review"]
    E --> F["/gido:verify"]
```

## Tips

- **Validate First**: Always run `/gido:check:spec` before implementation
- **Start with MVP**: Implement MVP tier first, add features incrementally
- **One Task at a Time**: Complete RED-GREEN-REFACTOR before next task
- **Watch Tests Fail**: Never skip RED verification
- **Keep Tests Green**: Fix failing tests immediately in REFACTOR

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check `.gido/specs/{name}/requirements.md` exists |
| "Validation failed" | Run `/gido:check:spec {name}` and fix EARS/RFC issues |
| "Test won't fail" | Check if feature already implemented |
| "Can't generate code" | Verify spec has valid MUST/SHALL requirements |
| "Coverage too low" | Add edge case tests to REFACTOR phase |

## Deprecated Commands

```bash
# Old command (deprecated, still works)
gido amen <spec>

# New command (preferred)
gido code create <spec>
```
