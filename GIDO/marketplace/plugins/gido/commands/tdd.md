---
name: gido:tdd
description: Use when implementing any feature or bugfix using Test-Driven Development cycle
cli_command: gido tdd [feature]
category: development
arguments:
  - name: feature
    description: Feature name to run TDD cycle for
    required: false
    type: string
  - name: --coverage
    description: Include coverage report
    required: false
    type: boolean
  - name: --watch
    description: Watch mode for file changes
    required: false
    type: boolean
examples:
  - command: gido tdd user-auth
    description: Run TDD cycle for user authentication
  - command: gido tdd --watch
    description: Start TDD watch mode
related:
  - gido:code:create
  - gido:code:review
  - superpowers:test-driven-development
workflows:
  - name: "TDD Development"
    steps:
      - gido:spec
      - gido:tdd
      - gido:code:review
      - gido:verify
---

# /gido:tdd - Test-Driven Development Cycle

## Overview

Execute the TDD (Test-Driven Development) cycle: RED (write failing test) → GREEN (make it pass) → REFACTOR (improve code).

**Core principle**: If you didn't watch the test fail, you don't know if it tests the right thing.

**Violating the letter of the rules is violating the spirit of the rules.**

## When to Use

**Always:**
- New features
- Bug fixes
- Refactoring
- Behavior changes

**Exceptions (ask first):**
- Throwaway prototypes
- Generated code
- Configuration files

Thinking "skip TDD just this once"? Stop. That's rationalization.

## CLI Command

```bash
gido tdd [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Feature name (optional in watch mode) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--coverage` | flag | Show coverage report | false |
| `--watch` | flag | Watch file changes | false |

## The Iron Law

```
NO PRODUCTION CODE WITHOUT A FAILING TEST FIRST
```

Write code before the test? Delete it. Start over.

**No exceptions:**
- Don't keep it as "reference"
- Don't "adapt" it while writing tests
- Don't look at it
- Delete means delete

Implement fresh from tests. Period.

## Red-Green-Refactor Cycle

```dot
digraph tdd_cycle {
    rankdir=LR;
    red [label="RED\nWrite failing test", shape=box, style=filled, fillcolor="#ffcccc"];
    verify_red [label="Verify fails\ncorrectly", shape=diamond];
    green [label="GREEN\nMinimal code", shape=box, style=filled, fillcolor="#ccffcc"];
    verify_green [label="Verify passes\nAll green", shape=diamond];
    refactor [label="REFACTOR\nClean up", shape=box, style=filled, fillcolor="#ccccff"];
    next [label="Next", shape=ellipse];

    red -> verify_red;
    verify_red -> green [label="yes"];
    verify_red -> red [label="wrong\nfailure"];
    green -> verify_green;
    verify_green -> refactor [label="yes"];
    verify_green -> green [label="no"];
    refactor -> verify_green [label="stay\ngreen"];
    verify_green -> next;
    next -> red;
}
```

### RED - Write Failing Test

Write one minimal test showing what should happen.

**Good Test:**
```rust
#[test]
fn test_login_with_valid_credentials_returns_token() {
    let response = auth::login("user@example.com", "validpass");
    assert!(response.token.is_some());
    assert_eq!(response.status, StatusCode::OK);
}
```
Clear name, tests real behavior, one thing

**Bad Test:**
```rust
#[test]
fn test_login_works() {
    // ... vague implementation details
}
```
Vague name, tests implementation not behavior

**Requirements:**
- One behavior
- Clear name
- Real code (no mocks unless unavoidable)

### Verify RED - Watch It Fail

**MANDATORY. Never skip.**

```bash
cargo test test_login_with_valid_credentials
```

Confirm:
- Test fails (not errors)
- Failure message is expected
- Fails because feature missing (not typos)

**Test passes?** You're testing existing behavior. Fix test.

**Test errors?** Fix error, re-run until it fails correctly.

### GREEN - Minimal Code

Write simplest code to pass the test.

**Good Implementation:**
```rust
pub fn login(email: &str, password: &str) -> AuthResponse {
    if validate_credentials(email, password) {
        AuthResponse { token: Some(generate_jwt()), status: StatusCode::OK }
    } else {
        AuthResponse { token: None, status: StatusCode::UNAUTHORIZED }
    }
}
```
Just enough to pass

**Bad Implementation:**
```rust
// ... over-engineered with options, configs, abstractions
```
Over-engineered

Don't add features, refactor other code, or "improve" beyond the test.

### Verify GREEN - Watch It Pass

**MANDATORY.**

```bash
cargo test
```

Confirm:
- Test passes
- Other tests still pass
- Output pristine (no errors, warnings)

**Test fails?** Fix code, not test.

**Other tests fail?** Fix now.

### REFACTOR - Clean Up

After green only:
- Remove duplication
- Improve names
- Extract helpers

Keep tests green. Don't add behavior.

## Usage Examples

### Basic TDD Cycle

```bash
gido tdd user-auth
```

**Output:**
```markdown
## TDD Cycle: user-auth

### Current: AUTH-001 - User Login

| Phase | Status | File |
|-------|--------|------|
| RED | ✅ Complete | tests/auth_test.rs |
| GREEN | 🔄 Running | src/auth.rs |
| REFACTOR | ⏳ Pending | - |

### Test Results
- Passing: 12 / Failing: 1
- Coverage: 72% → Target: 80%
```

### With Coverage Report

```bash
gido tdd user-auth --coverage
```

Shows detailed coverage breakdown by module.

### Watch Mode

```bash
gido tdd --watch
```

Automatically re-runs tests when files change.

## Constitution Compliance

| Rule | Severity | Description |
|------|----------|-------------|
| **K-TDD-001** | CRITICAL | Write failing test before production code |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SPEC-001** | CRITICAL | Only implement features in spec |

## Common Rationalizations

| Excuse | Reality |
|--------|---------|
| "Too simple to test" | Simple code breaks. Test takes 30 seconds. |
| "I'll test after" | Tests passing immediately prove nothing. |
| "Tests after achieve same goals" | Tests-after = "what does this do?" Tests-first = "what should this do?" |
| "Already manually tested" | Ad-hoc ≠ systematic. No record, can't re-run. |
| "Deleting X hours is wasteful" | Sunk cost fallacy. Keeping untested code is technical debt. |
| "TDD is dogmatic, I'm being pragmatic" | TDD IS pragmatic. Finds bugs faster than debugging. |

## Red Flags - STOP and Start Over

- Code before test
- Test after implementation
- Test passes immediately
- Can't explain why test failed
- Tests added "later"
- Rationalizing "just this once"
- "I already manually tested it"
- "It's about spirit not ritual"
- "Keep as reference" or "adapt existing code"
- "Already spent X hours, deleting is wasteful"
- "This is different because..."

**All of these mean: Delete code. Start over with TDD.**

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:code:create` | Generate code from spec with TDD |
| `/gido:code:review` | Review code after TDD |
| `/gido:verify` | Verify implementation complete |
| `superpowers:test-driven-development` | Full TDD methodology |

## Workflow Context

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C --> D["/gido:verify"]
```

## Tips

- **One behavior per test**: "and" in name? Split it
- **Clear names**: `test_login_works` → `test_login_with_valid_credentials_returns_token`
- **Real code**: Avoid mocks when possible
- **Watch it fail**: Never skip RED verification
