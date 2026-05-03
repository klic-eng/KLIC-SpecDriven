---
name: gido:project:init
description: GIDO 프로젝트 초기화 (.gido/ 생성)
cli_command: gido project init <name>
category: project
arguments:
  - name: name
    description: Feature or project name (e.g., user-auth)
    required: true
    type: string
  - name: --from-legacy
    description: Extract spec from existing codebase
    required: false
    type: boolean
options:
  - name: --from-legacy
    description: Extract spec from existing codebase
    type: boolean
    default: false
  - name: --template
    description: Template preset (default, minimal, full)
    type: string
    default: default
  - name: --tier
    description: Initial target tier (mvp, core, product, rfp)
    type: string
    default: mvp
  - name: --force
    description: Force re-initialization even if spec exists
    type: boolean
    default: false
examples:
  - command: gido project init user-auth
    description: Create new spec structure for user authentication
  - command: gido project init payment-system --from-legacy
    description: Extract spec from existing payment code
related:
  - gido:spec
  - gido:chobo new
workflows:
  - name: "New Feature Development"
    steps:
      - gido:project:init
      - gido:spec
      - gido:project:plan
      - gido:code:create
---

# /gido:project:init - Project/Feature Entry Point

> 📎 [Reference](references/project-init-reference.md)

## Overview

Creates the initial GIDO spec directory structure for a new project or feature. This is the starting point for all spec-driven development work.

**Core principle**: Every feature starts with a clear spec structure.

> 📎 [Reference](references/project-init-reference.md)

## When to Use
- 새로운 기능 개발 시작
- 새 프로젝트 생성
- 사용자 스토리 작업 시작

> 📎 [Reference](references/project-init-reference.md)

## Overview
- **Purpose**: [Why this feature exists]
- **Scope**: [What's included/excluded]

> 📎 [Reference](references/project-init-reference.md)

## Non-Functional Requirements

> 📎 [Reference](references/project-init-reference.md)

## Tips

- **Naming**: Use kebab-case for feature names (`payment-gateway` not `PaymentGateway`)
- **Scope**: Keep specs focused. One spec = one cohesive feature
- **Legacy**: `--from-legacy` works best with Rust code (syn parser), partial support for other languages

