---
name: code:review
description: 스펙 준수 기반 코드 리뷰
cli_command: gido code review [path]
category: code
arguments:
  - name: path
    description: File or directory to review
    required: false
    type: string
  - name: --staged
    description: Review only staged changes
    required: false
    type: boolean
  - name: --strict
    description: Strict mode (warnings as errors)
    required: false
    type: boolean
examples:
  - command: gido code review src/auth/
    description: Review auth module code
  - command: gido code review --staged
    description: Review staged changes only
related:
  - gido:code:create
  - gido:verify
  - gido:check:quality
  - superpowers:requesting-code-review
workflows:
  - name: "Code Review Workflow"
    steps:
      - gido:code:create
      - gido:code:tdd
      - gido:code:review
      - gido:verify
---

# /gido:code:review - Code Review

## Overview

Review implemented code for spec compliance, TDD verification, and quality standards. Ensures implementation matches requirements.

**Core principle**: Every code change should be reviewed before merge.

## When to Use
- After implementing feature from spec
- Before committing changes
- Reviewing pull request

> 📎 [Code Review (Reference)](references/code-review-reference.md)

## Tips

- **아티팩트 확인**: 리뷰 전 `.gido/artifacts/`에서 관련 아티팩트 로드 (아키텍처 결정, 명명 규칙 등)
- **Review Early**: Catch issues during TDD, not after
- **Check Spec First**: Verify spec compliance before quality
- **Use Strict Mode**: For important features or CI/CD
- **Document Exceptions**: Why MEDIUM issues were deferred
- **Focus on CRITICAL**: Don't get stuck on LOW issues
- **구조집약 검사**: 제거시험으로 통과모듈 식별, 집약도 평가, 분기점 확인

> 📎 [Troubleshooting](references/troubleshooting.md)

