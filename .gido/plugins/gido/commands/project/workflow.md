---
name: gido:project:workflow
description: 프로젝트 워크플로우 설정·관리
cli_command: gido project workflow <action> [args]
category: project
arguments:
  - name: action
    description: Workflow action (start, plan, feature, bugfix, list)
    required: true
    type: string
  - name: --args
    description: Additional workflow arguments
    required: false
    type: string
  - name: --parallel
    description: Number of parallel agents
    required: false
    type: number
options:
  - name: --args
    description: Additional workflow arguments
    type: string
  - name: --parallel
    description: Number of parallel agents (1-10)
    type: number
    default: 3
  - name: --dry-run
    description: Preview workflow without execution
    type: boolean
    default: false
  - name: --verbose
    description: Detailed workflow output
    type: boolean
    default: false
  - name: --agents
    description: Comma-separated agent list (tdd,security,tests,review)
    type: string
    default: tdd,security,tests
examples:
  - command: gido project workflow feature "payment system"
    description: Implement feature with parallel agents
  - command: gido project workflow bugfix "login error"
    description: Fix bug with systematic debugging
  - command: gido project workflow list
    description: List active workflows
related:
  - gido:flow
  - gido:project:plan
  - gido:debug
workflows:
  - name: "Workflow Orchestration"
    steps:
      - gido:project:workflow plan
      - gido:project:workflow feature
      - Review results
      - Verify
---

# /gido:project:workflow - Workflow Management

> 📎 [Reference](references/project-workflow-reference.md)

## Overview

Manage complex development workflows with parallel agent orchestration. Coordinate multiple agents for efficient feature development, bug fixing, and planning.

**Core principle**: Parallel execution. Multiple agents working independently = faster delivery.

## When to Use
- 복잡한 기능 구현
- 다각적인 버그 수정
- 병렬 작업 조율

> 📎 [Reference](references/project-workflow-reference.md)

## Parallel Execution

> 📎 [Reference](references/project-workflow-reference.md)

## Tips

- **Start with Plan**: Use `plan` action to create strategy
- **Use Parallel**: Leverage multiple agents for speed
- **Customize Agents**: Choose agents for specific needs
- **Review Output**: Check consolidated results
- **Dry Run First**: Use `--dry-run` to preview workflow

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Reference](references/project-workflow-reference.md)
