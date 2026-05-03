---
name: gido:project:worktree
description: Git worktree 격리 작업 공간 관리
cli_command: gido project worktree <action> [options]
category: project
arguments:
  - name: action
    description: Action (create, list, switch, finish, prune)
    required: true
    type: string
    choices: [create, list, switch, finish, prune]
  - name: --spec
    description: Spec ID to create worktree for
    required: false
    type: string
  - name: --branch
    description: Branch name (auto-generated from spec if omitted)
    required: false
    type: string
  - name: --base
    description: Base branch (default: main/master)
    required: false
    type: string
options:
  - name: --spec
    description: Spec ID to create worktree for
    type: string
  - name: --branch
    description: Branch name (auto-generated from spec if omitted)
    type: string
  - name: --base
    description: Base branch for worktree creation
    type: string
    default: main
  - name: --location
    description: Worktree directory location
    type: string
    default: .worktrees/
  - name: --no-setup
    description: Skip dependency installation
    type: boolean
    default: false
  - name: --no-verify
    description: Skip baseline test verification
    type: boolean
    default: false
  - name: --force
    description: Force operation (skip confirmation prompts)
    type: boolean
    default: false
examples:
  - command: gido project worktree create --spec AUTH-001
    description: Create worktree for AUTH-001 spec
  - command: gido project worktree list
    description: List all worktrees
  - command: gido project worktree finish --spec AUTH-001
    description: Finish work on AUTH-001 and cleanup
related:
  - gido:project:plan
  - gido:project:implement
  - gido:tdd
  - gido:verify
  - gido:check:gate
workflows:
  - name: "Worktree Development"
    steps:
      - gido:project:worktree create
      - gido:tdd
      - gido:verify
      - gido:project:worktree finish
---

# /gido:project:worktree - 격리 작업 공간 관리

> 📎 [Reference](references/project-worktree-reference.md)

## Overview

Git worktree로 격리된 작업 공간을 생성하고 관리합니다. 여러 기능을 동시에 병렬 개발할 수 있으며, 각 작업은 독립적인 디렉토리에서 진행됩니다.

**핵심 원칙**: 체계적 디렉토리 선택 + 안전 검증 + 품질 게이트 = 신뢰할 수 있는 격리

**시작 시 발표**: "gido:project:worktree 스킬을 사용하여 격리 작업 공간을 설정합니다."

## When to Use
- 새 스펙 구현 시작
- 여러 기능 병렬 개발
- 실험적 기능 개발

> 📎 [Reference](references/project-worktree-reference.md)

## Safety Rules
- .gitignore 확인 없이 worktree 생성
- 기준 테스트 실패 상태로 진행
- 폐기 확인 없이 강제 삭제

> 📎 [Reference](references/project-worktree-reference.md)

## Edge Cases

> 📎 [Reference](references/project-worktree-reference.md)

## Tips

- **스펙 기반 이름**: `--spec` 사용으로 일관된 이름 생성
- **병렬 개발**: 여러 worktree로 동시에 여러 기능 개발
- **실험 격리**: 위험한 변경은 worktree에서 안전하게 실험
- **정기 정리**: `prune`으로 고아 worktree 정리
- **품질 우선**: `finish` 전 항상 품질 게이트 실행

