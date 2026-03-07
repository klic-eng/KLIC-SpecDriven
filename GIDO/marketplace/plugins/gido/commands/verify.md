---
name: gido:verify
description: 구현 검증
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

**출력:**
```markdown
## 검증: user-auth

### 테스트 검증
✅ 통과한 테스트: 24/24 (100%)
✅ 커버리지: 87%
✅ 매핑된 요구사항: 8/8
✅ 테스트 격리: 통과

### 스펙 준수
✅ MUST 요구사항: 5/5 (100%)
✅ SHOULD 요구사항: 2/2 문서화됨
✅ 추가 기능: 0
✅ 요구사항 매핑: 완료

### 품질 기준
✅ 빌드: 통과
✅ 린터: 통과 (0개 경고)
✅ 타입 검사: 통과
✅ console.log 없음: 확인됨

### 헌법
✅ K-TDD-001: 테스트 먼저
✅ K-TDD-002: 테스트 있음
✅ K-SPEC-001: 스펙 기능만
✅ K-SEC-001: 시크릿 없음

### 보안
✅ 하드코딩된 시크릿 없음
✅ 입력 검증: 있음
✅ SQL 인젝션: 보호됨
✅ XSS: 보호됨

### 전체: ✅ 검증완료 - 머지 준비됨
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

### ✅ 검증완료 - 머지 준비됨

모든 검사 통과:
- 테스트: 100% 통과, ≥80% 커버리지
- 스펙: 100% MUST 요구사항
- 품질: 모든 기준 충족
- 헌법: 모든 규칙 준수
- 보안: 이슈 없음

**다음 단계:**
1. 변경사항 커밋
2. PR 생성
3. main으로 머지

### ⚠️ 경고와 함께 검증됨

모든 치명적 검사 통과, 경고 있음:
- 테스트 커버리지: 78% (80%에 근접)
- 1개 SHOULD 요구사항 연기됨
- 2개 MEDIUM 품질 이슈

**필요한 조치:**
1. 경고 문서화
2. MEDIUM 이슈에 대한 승인 획득
3. 주의하며 진행 가능

### ❌ 검증 실패 - 이슈 발견

치명적 검사 실패:
- 테스트 실패 또는
- 커버리지 < 80% 또는
- MUST 요구사항 누락 또는
| 헌법 규칙 위반

**필요한 조치:**
1. 모든 CRITICAL 이슈 수정
2. 검증 재실행
3. 머지 전 통과 필수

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
