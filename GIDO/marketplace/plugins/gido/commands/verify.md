---
name: gido:verify
description: Use when verifying implementation completeness against spec requirements, tests, and quality standards
cli_command: gido verify [feature]
category: development
arguments:
  - name: feature
    description: Feature name to verify
    required: false
    type: string
  - name: --quick
    description: Quick verification (tests only)
    required: false
    type: boolean
  - name: --all
    description: Verify all features
    required: false
    type: boolean
examples:
  - command: gido verify user-auth
    description: Verify user-auth implementation
  - command: gido verify --quick
    description: Quick test-only verification
related:
  - gido:code:create
  - gido:code:review
  - gido:check:quality
  - gido:analyze:gap
workflows:
  - name: "Verification Workflow"
    steps:
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:verify - Implementation Verification

## Overview

Verify that implementation is complete, tested, and ready for merge. Comprehensive check of spec compliance, test coverage, and quality standards.

**Core principle**: Don't merge without verification.

## When to Use

**Use when:**
- Completing feature implementation
- Before creating pull request
- Final checks before merge
- In CI/CD pipeline as quality gate

**Don't use when:**
- Just running tests (use test runner directly)
- Early development iteration (use `/gido:tdd` instead)
- Code review (use `/gido:code:review` first)

## CLI Command

```bash
gido verify [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Feature name to verify (verifies all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--quick` | flag | Quick verification (tests only) | false |
| `--all` | flag | Verify all implemented features | false |

## Verification Checklist

### 1. Test Verification

```bash
# Auto-detects package manager and runs tests
# Supports: cargo, npm, pnpm, yarn, bun, pytest
```

| Check | Criteria | Status |
|-------|----------|--------|
| All tests pass | 100% pass rate | ⬜ |
| Coverage threshold | ≥ 80% coverage | ⬜ |
| Test spec mapping | All requirements have tests | ⬜ |
| Test isolation | No test interdependencies | ⬜ |

### 2. Spec Compliance

| Check | Criteria | Status |
|-------|----------|--------|
| MUST requirements | 100% implemented | ⬜ |
| SHOULD requirements | Documented (implemented or deferred) | ⬜ |
| Extra features | 0 or documented | ⬜ |
| Requirements mapped | Code → requirements traceable | ⬜ |

### 3. Quality Standards

| Check | Criteria | Status |
|-------|----------|--------|
| Build success | `cargo build` / `npm run build` passes | ⬜ |
| Linter passes | `clippy` / `eslint` passes | ⬜ |
| Type check | `tsc` / `rust-analyzer` passes | ⬜ |
| No console.log | Zero `console.log` in source | ⬜ |
| Function size | All functions < 50 lines | ⬜ |
| File size | All files < 800 lines | ⬜ |

### 4. Constitution Rules

| Rule | Severity | Check | Status |
|------|----------|-------|--------|
| **K-TDD-001** | CRITICAL | Tests written before code | ⬜ |
| **K-TDD-002** | CRITICAL | No merge without tests | ⬜ |
| **K-SPEC-001** | CRITICAL | Only spec features implemented | ⬜ |
| **K-SEC-001** | CRITICAL | No hardcoded secrets | ⬜ |

### 5. Security Check

| Check | Criteria | Status |
|-------|----------|--------|
| No secrets | Zero hardcoded secrets | ⬜ |
| Input validation | All user inputs validated | ⬜ |
| SQL injection | Parameterized queries used | ⬜ |
| XSS prevention | Output sanitized | ⬜ |

## Usage Examples

### Verify Single Feature

```bash
gido verify user-auth
```

**Output:**
```markdown
## Verification: user-auth

### Test Verification
✅ Tests passing: 24/24 (100%)
✅ Coverage: 87%
✅ Requirements mapped: 8/8
✅ Test isolation: PASS

### Spec Compliance
✅ MUST requirements: 5/5 (100%)
✅ SHOULD requirements: 2/2 documented
✅ Extra features: 0
✅ Requirements mapped: Yes

### Quality Standards
✅ Build: PASS
✅ Linter: PASS (0 warnings)
✅ Type check: PASS
✅ No console.log: CONFIRMED

### Constitution
✅ K-TDD-001: Tests first
✅ K-TDD-002: Has tests
✅ K-SPEC-001: Spec-only features
✅ K-SEC-001: No secrets

### Security
✅ No hardcoded secrets
✅ Input validation: Present
✅ SQL injection: Protected
✅ XSS: Protected

### Overall: ✅ VERIFIED - Ready for merge
```

### Quick Verification

```bash
gido verify --quick
```

Only runs tests, skips quality and security checks.

### Verify All Features

```bash
gido verify --all
```

Verifies all implemented features in project.

## Verification Results

### ✅ VERIFIED - Ready for Merge

All checks pass:
- Tests: 100% pass, ≥80% coverage
- Spec: 100% MUST requirements
- Quality: All standards met
- Constitution: All rules followed
- Security: No issues found

**Next steps:**
1. Commit changes
2. Create pull request
3. Merge to main

### ⚠️ VERIFIED WITH WARNINGS

All critical checks pass, but warnings present:
- Test coverage: 78% (close to 80%)
- 1 SHOULD requirement deferred
- 2 MEDIUM quality issues

**Action required:**
1. Document warnings
2. Get approval for MEDIUM issues
3. Can proceed with caution

### ❌ NOT VERIFIED - Issues Found

Critical checks fail:
- Tests failing OR
- Coverage < 80% OR
- Missing MUST requirement OR
| Constitution rule violated

**Action required:**
1. Fix all CRITICAL issues
2. Re-run verification
3. Must pass before merge

## Package Manager Detection

Automatically detects and uses appropriate package manager:

| Language | Detection | Commands |
|----------|-----------|----------|
| Rust | `Cargo.toml` | `cargo build`, `cargo test`, `cargo clippy` |
| Node.js | `package.json` | `npm/pnpm/yarn/bun test`, `build`, `lint` |
| Python | `pytest.ini` or `pyproject.toml` | `pytest`, `mypy` |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:code:create` | Generate code from spec |
| `/gido:code:review` | Review code before verification |
| `/gido:check:quality` | Detailed quality analysis |
| `/gido:check:security` | Security-focused verification |
| `/gido:analyze:gap` | Spec vs code gap analysis |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C -->|✅| D["/gido:verify"]
    C -->|❌| B
    D -->|✅| E["Merge Ready"]
    D -->|❌| F["Fix Issues"]
```

## Tips

- **Run Full Verification**: Don't skip checks for speed
- **Fix Issues Immediately**: Don't accumulate technical debt
- **Document Warnings**: Keep record of why warnings were accepted
- **Use in CI/CD**: Add `gido verify` to quality gate
- **Verify Before Commit**: Don't commit unverified code

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Tests failing" | Fix failing tests, ensure coverage ≥80% |
| "Build failed" | Fix build errors before verification |
| "No package manager found" | Ensure `Cargo.toml`, `package.json`, or `pyproject.toml` exists |
| "Spec not found" | Create spec with `/gido:spec` first |
| "Coverage too low" | Add tests for uncovered requirements |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | All verified | Ready to merge |
| 1 | Tests failing | Fix tests |
| 2 | Coverage < 80% | Add more tests |
| 3 | Build failed | Fix build |
| 4 | Linter failed | Fix lint issues |
| 5 | Spec not found | Create spec first |
| 6 | Missing MUST requirement | Implement requirement |
| 7 | Constitution violation | Fix violation |
| 8 | Security issue | Fix security issue |

## Quality Standards Reference

### Code Style

- **Function size**: < 50 lines
- **File size**: < 800 lines
- **Nesting depth**: < 4 levels
- **Name length**: < 30 characters
- **Cyclomatic complexity**: < 10

### Error Handling

- All `Result`/`Option` properly handled
- No `unwrap()` without check
- All errors propagated correctly
- User-friendly error messages

### Documentation

- All public functions documented
- Complex algorithms have comments
- README updated if behavior changes
