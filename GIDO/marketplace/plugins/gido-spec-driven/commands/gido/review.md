---
name: review
description: Code review against spec and quality standards
argument-hint: [<path>] [--staged]
allowed-tools: Read, Bash, Glob, Grep
model: sonnet
skills: gido, gido/review
---

# /gido:review - Code Review

Review code against spec compliance and quality standards.

## Usage

```bash
/gido:review              # Review all changes
/gido:review src/auth/    # Review specific path
/gido:review --staged     # Review staged changes only
```

## Review Categories

### 1. Spec Compliance
- MUST requirements fulfilled
- SHOULD requirements addressed
- No features outside spec (SPEC_001)

### 2. TDD Verification
- Test coverage >= 80%
- All tests passing
- Tests reflect requirements

### 3. Code Quality
- Functions < 50 lines
- Files < 800 lines
- Nesting depth < 4 levels
- No console.log in production
- Proper error handling

### 4. Security (SEC_001)
- No hardcoded secrets
- Input validation
- SQL injection prevention
- XSS prevention

## Severity Levels

| Level | Description | Action |
|-------|-------------|--------|
| CRITICAL | Security vulnerability | Block merge |
| HIGH | Spec violation | Must fix |
| MEDIUM | Quality issue | Should fix |
| LOW | Style issue | Optional |

## Output Format

```markdown
## Code Review Results

### Spec Compliance
- MUST: 5/5 met
- SHOULD: 2/2 met
- SPEC_001: PASS

### TDD
- Coverage: 85%
- Tests: 24/24 passing

### Code Quality
- Style: PASS
- Security: 1 warning

### Summary
- CRITICAL: 0
- HIGH: 0
- MEDIUM: 1
- LOW: 2

**Verdict: APPROVE with minor fixes**
```

## Next Steps

1. Fix identified issues
2. `/gido:verify` - Re-verify
3. Commit and PR
