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
workflows:
  - name: "New Feature Development"
    steps:
      - gido:project:init
      - gido:spec
      - gido:harness:plan
      - gido:code:create
---

# GIDO 프로젝트 초기화 (.gido/ 생성)

> 📎 [Project Init (Reference)](references/project-init-reference.md)
> 📎 [설치 경로-파일 관계도](references/install-paths.md)

## Overview

Creates the initial GIDO spec directory structure for a new project or feature. This is the starting point for all spec-driven development work.

**Core principle**: Every feature starts with a clear spec structure.

## When to Use
- 새로운 기능 개발 시작
- 새 프로젝트 생성
- 사용자 스토리 작업 시작

## Steps
1. `.gido/specs/<name>/` 디렉토리 존재 확인 — 있고 `--force` 없으면 STOP
2. 디렉토리 구조 생성:
   - `requirements.md` — EARS 스펙 템플릿
   - `tasks.md` — 빈 태스크 목록
   - `acceptance.md` — 인수 기준 템플릿
3. `--from-legacy` 시: 기존 코드 스캔 → 요구사항 초안 추출 (`gido:analyze:reverse` 활용)
4. 완료 출력: 생성된 파일 목록 + 다음 권장 명령

## Tips

- **Naming**: Use kebab-case for feature names (`payment-gateway` not `PaymentGateway`)
- **Scope**: Keep specs focused. One spec = one cohesive feature
- **Legacy**: `--from-legacy` works best with Rust code (syn parser), partial support for other languages


