---
name: tdd
description: Execute TDD cycle (RED -> GREEN -> REFACTOR)
argument-hint: <feature-name> [--coverage] [--watch]
allowed-tools: Read, Write, Edit, Bash, Glob
model: sonnet
skills: gido, gido/tdd
---

# /gido:tdd - Test-Driven Development

Execute TDD cycle for feature implementation.

## Usage

```bash
/gido:tdd <feature>           # Basic TDD cycle
/gido:tdd <feature> --coverage  # Include coverage report
/gido:tdd --watch             # Watch mode
```

## TDD Cycle

```
1. RED: Write failing test
      |
      v
2. GREEN: Minimum code to pass
      |
      v
3. REFACTOR: Improve quality
      |
      +---> Loop back to RED
```

## Constitution Rules

- **TEST_001**: Write failing test BEFORE production code
- **TEST_002**: No merge without tests

## Coverage Target

- Minimum: 80%
- Ideal: 90%+

## Next Steps

1. `/gido:verify` - Verification
2. `/gido:review` - Code review
