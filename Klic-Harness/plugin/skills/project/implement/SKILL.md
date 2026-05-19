---
name: project:implement
description: 스펙 티어별 순차 TDD 구현
cli_command: gido project implement [feature] [options]
category: implementation
arguments:
  - name: feature
    description: Feature name (e.g., draft-publish)
    required: false
    type: string
options:
  - name: --task
    description: Start from specific task (e.g., 2.1)
    required: false
    type: string
  - name: --continue
    description: Continue from previous task
    required: false
    type: boolean
  - name: --skip-to
    description: Skip to specific tier (mvp, core, product)
    required: false
    type: string
  - name: --dry-run
    description: Show execution plan without running
    required: false
    type: boolean
examples:
  - command: gido implement draft-publish
    description: Implement all tasks sequentially
  - command: gido implement --task 2.1
    description: Start from specific task
related:
  - gido:project:plan
  - gido:verify
  - gido:code:review
workflows:
  - name: "Sequential Implementation Workflow"
    steps:
      - gido plan <feature>
      - gido implement <feature>
      - Review progress at each task
      - gido verify
      - gido review
---

> 📎 [Project Implement (Reference)](references/project-implement-reference.md)

## Overview

Implement planned tasks sequentially using TDD methodology. Executes tasks one by one with RED-GREEN-REFACTOR cycles, updating progress as you go.

**Core principle**: Methodical, sequential implementation. One task at a time with full test coverage.


## When to Use
- `/gido:project:plan`에서 생성된 작업 목록 실행
- 순차적이고 제어된 구현 선호
- 각 작업 진행 전 검토 필요

## Steps

1. Load `.gido/specs/{feature}/tasks.md` — error if missing
2. For each pending task: **RED** (write failing test) → **GREEN** (minimal impl) → **REFACTOR** — never skip RED
3. Gate check: tests pass AND coverage >= 80% before marking task complete
4. Save checkpoint after each task; prompt Y/n/q to continue or pause
5. On completion: output summary with file count, assertions, coverage

## Tips

- **Use `--list`**: Review all tasks before starting
- **Start Specific**: Use `--task` to begin at specific task
- **Checkpoints**: Each task is a natural checkpoint
- **Continue**: Use `--continue` after interruption
- **Review**: Inspect code before continuing

> 📎 [Troubleshooting](references/troubleshooting.md)



> 📎 [Exit Codes](references/exit-codes.md)
