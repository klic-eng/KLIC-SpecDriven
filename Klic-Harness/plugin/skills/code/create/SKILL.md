---
name: code:create
description: 스펙 기반 TDD 코드 생성
cli_command: gido code create <spec>
category: code
arguments:
  - name: spec
    description: Spec name to generate code from
    required: true
    type: string
  - name: --tier
    description: Target tier (mvp|core|product|rfp)
    required: false
    type: string
  - name: --task
    description: Implement specific task only
    required: false
    type: string
  - name: --continue
    description: Continue previous implementation
    required: false
    type: boolean
examples:
  - command: gido code create user-auth
    description: Generate code for user authentication spec
  - command: gido code create payment-gateway --tier mvp
    description: Implement MVP tier only
related:
  - gido:spec
  - gido:code:tdd
  - gido:code:review
  - gido:verify
workflows:
  - name: "Code Generation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:code:create - Spec to Code (TDD Generation)

## Overview

Generate implementation code from spec requirements using Test-Driven Development. Converts "기도" (prayer/spec) into "아멘" (amen/code).

**Core principle**: Every line of production code has a corresponding test and requirement.

> **아멘(Amen)** = Code generation/implementation (manifestation of spec)

## When to Use
- Implementing a feature from validated spec
- Converting requirements to test code
- Running TDD cycle for spec requirements

> 📎 [Code Create (Reference)](references/code-create-reference.md)

## Tips

- **아티팩트 확인**: 코드 생성 전 `.gido/artifacts/`에서 `consult_when`이 현재 작업과 관련된 아티팩트를 로드 (스키마, API 스펙, 명명 규칙 등)
- **Validate First**: Always run `/gido:check:spec` before implementation
- **Start with MVP**: Implement MVP tier first, add features incrementally
- **One Task at a Time**: Complete RED-GREEN-REFACTOR before next task
- **Watch Tests Fail**: Never skip RED verification
- **Keep Tests Green**: Fix failing tests immediately in REFACTOR

> 📎 [Troubleshooting](references/troubleshooting.md)

