---
name: gido:code:debug
description: 체계적 디버깅
cli_command: gido debug [file] [options]
category: debug
arguments:
  - name: file
    description: File to debug (optional, auto-detects)
    required: false
    type: string
  - name: --error
    description: Specific error message to debug
    required: false
    type: string
  - name: --trace
    description: Analyze stack trace
    required: false
    type: boolean
examples:
  - command: gido debug
    description: Debug with auto-detection
  - command: gido debug src/auth.rs
    description: Debug specific file
  - command: gido debug --error "TypeError"
    description: Debug specific error
related:
  - gido:fix
  - gido:code:review
  - gido:validate
workflows:
    - name: "Debug Workflow"
    steps:
      - gido:debug
      - Identify root cause
      - Apply minimal fix
      - gido:validate
      - Test
---

# /gido:debug - Systematic Debugging

## Overview

5-step systematic debugging process for isolating and fixing bugs. Structured approach replaces trial-and-error with methodical problem-solving.

**Core principle**: Debug systematically. Reproduce → Analyze → Hypothesize → Verify → Fix.

## When to Use

**Use when:**
- Investigating bugs
- Analyzing errors
- Understanding failures
- Root cause analysis
- Complex issues

**Don't use when:**
- Simple errors (use `gido fix` instead)
- Type errors (use `gido fix type` instead)
- Quick fixes (use editor instead)

## CLI Command

```bash
gido debug [file] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `file` | string | No | File to debug (auto-detects if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--error` | string | Specific error message | Auto-detected |
| `--trace` | flag | Analyze stack trace | false |
| `--verbose` | flag | Detailed debug output | false |
| `--interactive` | flag | Interactive debugging mode | false |

## 5-Step Debugging Process

### Step 0: Change Trace (변경 추적) — MANDATORY

에러를 분석하기 전에, **어떤 변경이 이 에러를 유발했는지** 먼저 추적:

```bash
git log --oneline -10        # 최근 변경 확인
git diff HEAD~1              # 직전 변경 내용
git log --all -- <file>      # 에러 파일 변경 이력
```

판단:
- 내 최근 수정이 원인 → 해당 수정의 근본 원인 수정
- 이전 세션 수정이 원인 → 해당 커밋 추적
- 불분명 → 사용자에게 "이 에러가 언제부터 발생했는지" 확인

**핵심**: 에러가 발생한 코드 ≠ 에러를 유발한 코드. 코드베이스는 구현 중이므로 "완성품"으로 전제하지 않는다.

### Step 1: Reproduce (재현)

Recreate the bug consistently:

```markdown
## Bug: Login fails with special characters

### Reproduction Steps
1. Navigate to /login
2. Enter email: test@example.com
3. Enter password: P@$$w0rd!
4. Click Login

### Observed Behavior
Error: 500 Internal Server Error
```

### Step 2: Analyze (분석)

Analyze error and stack trace:

```markdown
### Error Analysis

**Error Message**: `TypeError: Cannot read property 'hash' of undefined`

**Stack Trace**:
```
at parsePassword (src/auth/login.ts:42)
at authenticate (src/auth/login.ts:28)
at loginHandler (src/api/auth.ts:88)
```

**Analysis**:
- Error occurs in parsePassword function
- hash property is undefined
- Likely cause: Missing salt parameter
```

### Step 3: Hypothesize (가설)

Generate possible root causes:

```markdown
### Hypotheses (Ranked by Probability)

1. **High Probability (85%)** - Missing salt parameter
   - Hash function requires salt but not provided
   - Evidence: hash property undefined

2. **Medium Probability (40%)** - Invalid password format
   - Special characters break parser
   - Evidence: Error occurs with special chars

3. **Low Probability (10%)** - Environment issue
   - Missing crypto library
   - Evidence: Would fail earlier
```

### Step 4: Verify (검증)

Test each hypothesis:

```markdown
### Verification Tests

#### Hypothesis 1: Missing salt (HIGH)
```bash
# Test: Add salt parameter
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, salt);
```
Result: ✅ Bug reproduced with fix

#### Hypothesis 2: Invalid format (MEDIUM)
```bash
# Test: Sanitize input first
- const hash = crypto.hash(password);
+ const hash = crypto.hash(sanitize(password));
```
Result: ❌ Bug still occurs

### Conclusion
Hypothesis 1 confirmed: Missing salt parameter
```

### Step 5: Fix (수정)

Apply minimal fix:

```diff
### Fix Applied
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, config.salt);
```

### Verification
```bash
✅ Fix applied
✅ Bug no longer reproducible
✅ Tests: 24/24 passing
✅ Edge cases tested
```

## Usage Examples

### Auto-Detect and Debug

```bash
gido debug
```

Auto-detects recent errors and starts debugging.

### Debug Specific File

```bash
gido debug src/auth/login.rs
```

Focuses debugging on specific file.

### Debug Specific Error

```bash
gido debug --error "TypeError: Cannot read property"
```

Investigates all instances of this error.

### Stack Trace Analysis

```bash
gido debug --trace
```

Analyzes stack traces for root cause.

### Interactive Debugging

```bash
gido debug --interactive
```

Guides through debugging process interactively.

## Debug Patterns

### 1. Binary Search Debugging

Isolate problem by halving search space:

```bash
# 1. Comment out half the code
# 2. Test if bug still occurs
# 3. Keep relevant half, discard other half
# 4. Repeat until bug isolated
```

### 2. Rubber Duck Debugging

Explain code line by line to find logic errors:

```bash
gido debug --interactive --method rubber-duck
```

### 3. Null Pointer Analysis

Trace undefined/null values:

```
Error: Cannot read property 'x' of undefined
       ↑
    Trace back to find undefined variable
```

### 4. Concurrency Bugs

Debug race conditions and timing issues:

```bash
# Add logging to identify race
# Use debugger to pause execution
# Add delays to expose timing issues
```

## Debug Output

### Full Debug Report

```bash
gido debug src/auth/login.rs --verbose
```

**출력:**
```markdown
## 디버그 보고서: src/auth/login.rs

### 버그 요약
- **설명**: 특수 문자가 포함된 비밀번호로 로그인 실패
- **심각도**: 높음 (인증 오류)
- **빈도**: 항상 (100% 재현 가능)

### 재현
- **단계**: 위 참조
- **환경**: Production, Node 18, PostgreSQL 14
- **데이터**: test@example.com / P@$$w0rd!

### 근본 원인
- **위치**: src/auth/login.ts:42
- **문제**: 해시 함수에 salt 매개변수 누락
- **유형**: 필수 매개변수 누락

### 적용된 수정
```diff
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, config.salt);
```

### 검증
- ✅ 버그 수정됨
- ✅ 모든 테스트 통과
- ✅ 엣지 케이스 커버됨
- ✅ 회귀 없음

### 소요 시간
- 분석: 15분
- 수정: 2분
- 검증: 8분
- **전체**: 25분
```

## Error Categories

### By Severity

| 심각도 | 설명 | 조치 시간 |
|----------|-------------|-------------|
| 치명적 | 애플리케이션 중단 | 즉시 |
| 높음 | 주요 기능 오동작 | 4시간 이내 |
| 중간 | 사소한 기능 오동작 | 24시간 이내 |
| 낮음 | 미관 문제 | 편할 때 |

### 유형별

| 유형 | 예시 | 디버깅 접근법 |
|------|----------|---------------|
| 로직 | 잘못된 알고리즘, 엣지 케이스 | 고무 오리, 추적 |
| 상태 | 예상치 못한 상태, 경쟁 조건 | 로깅, 중단점 |
| 타입 | 타입 불일치, null 참조 | 타입 체커, null 확인 |
| 환경 | 의존성 누락, 구성 문제 | 환경 확인 |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:fix` | Quick error fixing |
| `/gido:code:review` | Code review for issues |
| `/gido:validate` | Validate after fix |

## Tips

- **Reproduce First**: Consistent reproduction is key
- **Take Notes**: Document each step and observation
- **One Change at a Time**: Isolate variables
- **Use Version Control**: Git bisect to find when bug introduced
- **Add Logging**: Strategic logging for investigation

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Cannot reproduce" | Get exact reproduction steps from reporter |
| "Multiple causes" | Break down into individual issues |
| "Intermittent bug" | Add logging, use debugger, stress test |
| "No stack trace" | Enable better error reporting |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Debug complete, fix applied | Run tests |
| 1 | Bug not reproducible | Get better reproduction steps |
| 2 | Root cause not found | Use deeper analysis tools |
| 3 | Fix failed | Try alternative fix |

## Debug Best Practices

### 1. Documentation

```markdown
## Bug Report Template

### Bug Description
Clear description of what went wrong

### Reproduction Steps
1. Step one
2. Step two
3. Step three

### Expected Behavior
What should happen

### Actual Behavior
What actually happened

### Environment
- OS:
- Version:
- Browser/Runtime:
```

### 2. Systematic Process

```
1. Reproduce ✅
2. Analyze ✅
3. Hypothesize ✅
4. Verify ✅
5. Fix ✅
```

### 3. Fix Validation

- Minimal change only
- No feature additions
- Tests still pass
- No regressions
- Spec compliance maintained

### 4. Prevention

- Add unit test for bug scenario
- Update documentation
- Add validation for edge cases
- Review similar code for same issue
```

## Git Bisect

For bugs introduced over time:

```bash
# Find when bug was introduced
git bisect start
git bisect bad HEAD    # Current version has bug
git bisect good v1.0.0  # Known good version
git bisect run        # Auto-find commit

# Result: Bug introduced in abc1234
```

## Performance Debugging

Debugging performance issues:

```bash
gido debug --type performance --file src/api/handler.rs
```

**Approach:**
1. Profile to find slow functions
2. Analyze complexity
3. Check database queries
4. Review algorithm efficiency
5. Add caching if appropriate
```
