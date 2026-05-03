---
name: gido:project:implement
description: 스펙 티어별 순차 TDD 구현
cli_command: gido implement [feature] [options]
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
  - gido:plan
  - gido:amen
  - gido:verify
  - gido:review
workflows:
  - name: "Sequential Implementation Workflow"
    steps:
      - gido plan <feature>
      - gido implement <feature>
      - Review progress at each task
      - gido verify
      - gido review
---

> 📎 [Reference](references/project-implement-reference.md)

## Overview

Implement planned tasks sequentially using TDD methodology. Executes tasks one by one with RED-GREEN-REFACTOR cycles, updating progress as you go.

**Core principle**: Methodical, sequential implementation. One task at a time with full test coverage.

> 📎 [Reference](references/project-implement-reference.md)

## When to Use
- `/gido:plan`에서 생성된 작업 목록 실행
- 순차적이고 제어된 구현 선호
- 각 작업 진행 전 검토 필요

## Task Discovery

> 📎 [Reference](references/project-implement-reference.md)

## Progress Tracking

> 📎 [Reference](references/project-implement-reference.md)

## Tips

- **Use `--list`**: Review all tasks before starting
- **Start Specific**: Use `--task` to begin at specific task
- **Checkpoints**: Each task is a natural checkpoint
- **Continue**: Use `--continue` after interruption
- **Review**: Inspect code before continuing

> 📎 [Troubleshooting](references/troubleshooting.md)

## Task Naming Convention

> 📎 [Reference](references/project-implement-reference.md)

## Resuming Implementation

> 📎 [Reference](references/project-implement-reference.md)
