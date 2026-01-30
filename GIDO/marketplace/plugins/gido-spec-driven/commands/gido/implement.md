---
name: implement
description: Sequential task implementation
argument-hint: <feature-name> [--task <id>] [--continue]
allowed-tools: Read, Write, Edit, Bash, Glob, Grep
model: sonnet
skills: gido, gido/tdd
---

# /gido:implement - Sequential Implementation

Implement tasks sequentially from the plan.

## Usage

```bash
/gido:implement <feature>           # Start from beginning
/gido:implement <feature> --task 2.1  # Start from specific task
/gido:implement --continue          # Continue previous work
```

## Process

1. Load tasks from `.gido/specs/{feature}/tasks.md`
2. Check current progress
3. Execute TDD cycle for next task
4. Update task status
5. Move to next task

## Difference from /gido:amen

| Command | Characteristic |
|---------|----------------|
| `/gido:amen` | Full feature TDD (automatic) |
| `/gido:implement` | Task-by-task (interactive) |

## Output Format

```markdown
## Implementation Progress: {feature}

### Current Task: 2.1 Save Draft API

**Requirement**: DRAFT-001
WHEN user saves content as draft
THE SYSTEM SHALL record version and return Draft ID (MUST)

### TDD Progress
1. RED: Test written
2. GREEN: Implementing...
3. REFACTOR: Pending
```

## Next Steps

1. `/gido:verify` - Verify work
2. `/gido:review` - Code review
