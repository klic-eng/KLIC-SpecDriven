---
name: gido:code:create
description: Use when generating code from spec using TDD methodology, creating implementation from requirements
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

**Output:**
```markdown
## Code Generation: user-auth

### Spec Analysis
- Requirements found: 12 (9 MUST, 3 SHOULD)
- Target tier: MVP (✅)
- Estimated tasks: 8

### Task Breakdown
- [ ] 1.1 User model (G-SFR-AUTH-001)
- [ ] 1.2 Password hashing (G-SFR-AUTH-002)
- [ ] 1.3 JWT generation (G-SFR-AUTH-003)
- [ ] 2.1 Login API (G-SFR-API-001)
- [ ] 2.2 Logout API (G-SFR-API-002)
- [ ] 3.1 Token validation middleware (G-SFR-SER-001)

### TDD Cycle Starting
Task: 1.1 User model
[RED] Writing test...
[GREEN] Implementation...
[REFACTOR] Quality checks...
✅ Complete

Next: 1.2 Password hashing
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
