# GIDO Code Review Guide

코드 리뷰 체크리스트 및 가이드입니다.

## Review Categories

### 1. Spec Compliance

- [ ] All MUST requirements implemented
- [ ] All SHOULD requirements addressed (or justified if skipped)
- [ ] No features outside spec (K-SPEC-001 violation)
- [ ] Requirement IDs traceable to code

### 2. TDD Verification

- [ ] Tests exist for all requirements
- [ ] Tests written before implementation (K-TDD-001)
- [ ] Coverage >= 80%
- [ ] All tests passing
- [ ] Edge cases covered

### 3. Code Quality

**Size Limits:**
- [ ] Functions < 50 lines
- [ ] Files < 800 lines
- [ ] Nesting depth < 4 levels

**Style:**
- [ ] Consistent naming conventions
- [ ] No console.log in production code
- [ ] Proper error handling
- [ ] No magic numbers/strings

### 4. Security (K-SEC-001)

- [ ] No hardcoded secrets
- [ ] Input validation on all user data
- [ ] SQL injection prevention
- [ ] XSS prevention
- [ ] Proper authentication checks

## Severity Levels

| Level | Description | Action Required |
|-------|-------------|-----------------|
| CRITICAL | Security vulnerability | Block merge |
| HIGH | Spec violation or major bug | Must fix |
| MEDIUM | Code quality issue | Should fix |
| LOW | Style or minor improvement | Optional |

## Review Output Format

```markdown
## Code Review Results

### Spec Compliance
- MUST requirements: 5/5 met
- SHOULD requirements: 2/2 met
- Extra features: None (K-SPEC-001: PASS)

### TDD Verification
- Test coverage: 85%
- Tests passing: 24/24
- K-TDD-001 compliance: PASS

### Code Quality
- Style guide: PASS
- Size limits: PASS
- Error handling: 1 issue found

### Security
- K-SEC-001: PASS
- Input validation: 1 warning

### Issues Found

**MEDIUM** - auth.ts:42
Missing error handling for network timeout
```typescript
// Current
const user = await fetchUser(id);

// Suggested
const user = await fetchUser(id).catch(handleTimeout);
```

**LOW** - utils.ts:15
Consider extracting magic number to constant
```typescript
// Current
if (retries > 3) { ... }

// Suggested
const MAX_RETRIES = 3;
if (retries > MAX_RETRIES) { ... }
```

### Summary
- CRITICAL: 0
- HIGH: 0
- MEDIUM: 1
- LOW: 2

**Verdict: APPROVE with minor fixes**
```

## Review Checklist Commands

```bash
# Run all checks
bun run lint && bun run typecheck && bun test --coverage

# Security scan
bun run audit

# Check for secrets
grep -r "password\|secret\|api_key" --include="*.ts" src/
```
