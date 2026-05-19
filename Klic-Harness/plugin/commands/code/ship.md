---
name: gido:code:ship
description: 스펙 준수 검증 → 품질 게이트 → 테스트 → 버전범프 → CHANGELOG → PR 생성 전체 파이프라인
cli_command: gido code ship [options]
claude_only: true
category: code
arguments:
  - name: --spec
    description: Target spec to ship (default: all changed specs)
    required: false
    type: string
  - name: --tier
    description: Target tier threshold (mvp|core|product|rfp)
    required: false
    type: string
  - name: --skip-review
    description: Skip pre-landing review (NOT recommended)
    required: false
    type: boolean
  - name: --skip-tests
    description: Skip test execution (ONLY for doc-only changes)
    required: false
    type: boolean
  - name: --dry-run
    description: Preview all steps without executing
    required: false
    type: boolean
  - name: --base
    description: Override base branch detection
    required: false
    type: string
  - name: --version-bump
    description: Force version bump level (micro|patch|minor|major)
    required: false
    type: string
examples:
  - command: gido code ship
    description: Ship all changes with full pipeline
  - command: gido code ship --spec user-auth --tier mvp
    description: Ship specific spec at MVP tier
  - command: gido code ship --dry-run
    description: Preview ship pipeline without executing
related:
  - gido:code:create
  - gido:code:review
  - gido:code:fix
  - gido:check:gate
  - gido:verify
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:check:gate --strict
      - gido:code:ship
---

# /gido:code:ship

스펙 준수 검증부터 PR 생성까지의 전체 출하 파이프라인.

**MANUAL TRIGGER ONLY**: 사용자가 `/gido:code:ship`을 직접 입력했을 때만 실행.

## Quick Start

```bash
gido code ship              # 전체 파이프라인 실행
gido code ship --dry-run    # 미리보기
gido code ship --spec user-auth --tier mvp  # 특정 스펙만
```

## Steps

1. Detect base branch; run spec compliance check then quality gate (`gido check gate --strict`)
2. Merge base branch, run tests, classify failures; audit coverage + regression suite
3. Bump version (VERSION + Cargo.toml), auto-generate CHANGELOG with spec IDs, update spec status to "implemented"
4. Generate git trailer (Confidence + Scope-risk auto-calculated from test results)
5. Group commits for bisectability; run final verification gate; push and create PR. Never force push.

> 📎 [Reference](references/code-ship-reference.md)
