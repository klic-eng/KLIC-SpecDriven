---
name: gido:debug
description: Use when systematically debugging bugs with 5-step process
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

**Output:**
```markdown
## Debug Report: src/auth/login.rs

### Bug Summary
- **Description**: Login fails with special characters in password
- **Severity**: HIGH (authentication broken)
- **Frequency**: Always (100% reproducible)

### Reproduction
- **Steps**: See above
- **Environment**: Production, Node 18, PostgreSQL 14
- **Data**: test@example.com / P@$$w0rd!

### Root Cause
- **Location**: src/auth/login.ts:42
- **Issue**: Missing salt parameter in hash function
- **Type**: Missing required parameter

### Fix Applied
```diff
- const hash = crypto.hash(password);
+ const hash = crypto.hash(password, config.salt);
```

### Verification
- ✅ Bug fixed
- ✅ All tests passing
- ✅ Edge cases covered
- ✅ No regressions introduced

### Time Spent
- Analysis: 15 minutes
- Fix: 2 minutes
- Verification: 8 minutes
- **Total**: 25 minutes
```

## Error Categories

### By Severity

| Severity | Description | Action Time |
|----------|-------------|-------------|
| CRITICAL | Application down | Immediate |
| HIGH | Major feature broken | Within 4 hours |
| MEDIUM | Minor feature broken | Within 24 hours |
| LOW | Cosmetic issue | When convenient |

### By Type

| Type | Examples | Debug Approach |
|------|----------|---------------|
| Logic | Wrong algorithm, edge case | Rubber duck, trace |
| State | Unexpected state, race condition | Logging, breakpoints |
| Type | Type mismatch, null reference | Type checker, null checks |
| Environment | Missing deps, config issues | Check environment |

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
