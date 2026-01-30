---
name: verify
description: Verify implementation against spec (tests, coverage, compliance)
argument-hint: <feature-name> [--quick] [--all]
allowed-tools: Read, Bash, Glob, Grep
model: sonnet
skills: gido
---

# /gido:verify - Implementation Verification

Verify that implementation meets spec and quality standards.

## Usage

```bash
/gido:verify <feature>     # Verify specific feature
/gido:verify <feature> --quick  # Quick verification (tests only)
/gido:verify --all         # Verify all features
```

## Verification Checklist

### 1. Test Verification
- [ ] All tests passing
- [ ] Coverage >= 80%
- [ ] Tests reflect requirements

### 2. Spec Compliance
- [ ] MUST requirements: 100% implemented
- [ ] SHOULD requirements: Addressed or justified
- [ ] No extra features (SPEC_001)

### 3. Quality Verification
- [ ] Build success
- [ ] Lint passing
- [ ] Type check passing

### 4. Constitution Compliance
- [ ] TEST_001: Tests written first
- [ ] TEST_002: No untested code
- [ ] SPEC_001: Only spec features

## Commands Executed

```bash
# Run tests
bun test  # or npm/pnpm/yarn

# Coverage
bun run test:coverage

# Build verification
bun run build && bun run lint && bun run typecheck
```

## Output Format

```markdown
## Verification Results: {feature}

### Tests
- Passing: 24/24
- Coverage: 87%

### Spec Compliance
- MUST: 5/5 (100%)
- SHOULD: 2/2 (100%)

### Quality
- Build: PASS
- Lint: PASS
- Types: PASS

### Result: PASS
```

## Next Steps

1. `/gido:review` - Code review
2. Commit and create PR
