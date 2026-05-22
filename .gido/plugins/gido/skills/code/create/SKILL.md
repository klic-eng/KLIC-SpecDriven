---
name: gido:code:create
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
  - gido:harness:verify
workflows:
  - name: "Code Generation Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:code:create
      - gido:code:review
      - gido:harness:verify
---

# 스펙 기반 TDD 코드 생성

## Overview

Generate implementation code from spec requirements using Test-Driven Development. Converts "기도" (prayer/spec) into "아멘" (amen/code).

**Core principle**: Every line of production code has a corresponding test and requirement.

> **아멘(Amen)** = Code generation/implementation (manifestation of spec)

## 라우팅 규칙 (harness 파이프라인 우선)

`.gido/specs/<spec>/tasks.md` 가 존재하면 **반드시 harness:build 파이프라인을 사용**한다.

| 조건 | 실행 경로 |
|------|----------|
| tasks.md **존재** | `gido:harness:build` (Task(corpus) + Phase Gate + Evidence Contract) |
| tasks.md **없음** | 이 스킬 직접 실행 (단순 유틸리티·스크립트) |

tasks.md 없이 새 기능을 구현하는 경우는 먼저 `gido:project:workflow plan <spec>`으로 태스크를 생성한다.

> ⚠️ **tasks.md 없는 경로에서도 K-TDD-001은 유효하다.** 반드시 아래 순서를 지킨다:
> 1. **RED** — 실패하는 테스트 먼저 작성. 실패 확인 필수 (빨간불 없으면 무효)
> 2. **GREEN** — 테스트를 통과하는 최소 코드 작성
> 3. **REFACTOR** — 동작 유지하면서 코드 품질 개선
>
> "간단한 유틸이라서" 이유로 RED를 건너뛰는 것은 K-TDD-001 CRITICAL 위반이다.

## When to Use
- Implementing a feature from validated spec
- Converting requirements to test code
- Running TDD cycle for spec requirements

> 📎 [Code Create (Reference)](references/code-create-reference.md)

## Tips

- **Validate First**: Always run `/gido:check:spec` before implementation
- **Start with MVP**: Implement MVP tier first, add features incrementally
- **One Task at a Time**: Complete RED-GREEN-REFACTOR before next task
- **Watch Tests Fail**: Never skip RED verification
- **Keep Tests Green**: Fix failing tests immediately in REFACTOR

> 📎 [Troubleshooting](references/troubleshooting.md)

