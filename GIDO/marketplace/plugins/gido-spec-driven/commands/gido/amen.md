---
name: amen
description: Convert spec to code via TDD (Prayer -> Amen = Spec -> Code)
argument-hint: <feature-name> [--task <id>] [--continue]
allowed-tools: Read, Write, Edit, Bash, Glob, Grep
model: sonnet
skills: gido, gido/tdd
---

# /gido:amen - Spec to Code (TDD)

Convert specification (Prayer/Gido) into working code (Amen) using TDD.

> **Amen** = Code generation/implementation (realization of spec)

## Usage

```bash
/gido:amen <feature>              # Implement full feature
/gido:amen <feature> --task 2.1   # Implement specific task
/gido:amen --continue             # Continue previous work
```

## Process

1. Load spec from `.gido/specs/{feature}/requirements.md`
2. Load tasks from `.gido/specs/{feature}/tasks.md`
3. For each MUST/SHALL requirement:
   - RED: Write failing test
   - GREEN: Write minimum code to pass
   - REFACTOR: Improve code quality

## TDD Cycle

```
1. RED: Write failing test first
      |
      v
2. GREEN: Minimum code to pass
      |
      v
3. REFACTOR: Improve quality
```

## Constitution Rules

- **SPEC_001**: Only implement what's in requirements.md
- **TEST_001**: Write failing test before production code
- **TEST_002**: No merge without tests

## Output

- Test files in `tests/` or `*.test.ts`
- Implementation files
- Updated `tasks.md` with completion status

## Next Steps

1. `/gido:verify {feature}` - Verify implementation
2. `/gido:review` - Code review
