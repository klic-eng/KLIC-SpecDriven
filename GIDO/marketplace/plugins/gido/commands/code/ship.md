---
name: gido:code:ship
description: 코드 출하 파이프라인 (검증→게이트→테스트→버전→PR)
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
  - gido:harness:verify
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:check:gate --strict
      - gido:code:ship
---

# 코드 출하 파이프라인 (검증→게이트→테스트→버전→PR)

스펙 준수 검증부터 PR 생성까지의 전체 출하 파이프라인.

**MANUAL TRIGGER ONLY**: 사용자가 `/gido:code:ship`을 직접 입력했을 때만 실행.

## Quick Start

```bash
gido code ship              # 전체 파이프라인 실행
gido code ship --dry-run    # 미리보기
gido code ship --spec user-auth --tier mvp  # 특정 스펙만
```

## 실행 규칙

**5단계를 중단 없이 순서대로 실행한다.** 각 단계 완료 즉시 다음 단계로 진행한다.

단, 다음 경우에는 사용자 확인 후 진행한다:
- Step 5에서 force push가 필요한 상황 감지 시 (대신 일반 push를 시도하거나 중단)
- `--dry-run` 모드: 각 단계를 실제 실행 없이 미리보기만 출력

## Steps

1. **베이스 브랜치 감지 → 스펙 준수 검사 → 품질 게이트** (`gido check gate --strict`) → 즉시 Step 2
2. **베이스 머지 → 테스트 실행 → 실패 분류 → 커버리지 감사** → 즉시 Step 3
3. **버전 범프** (VERSION + Cargo.toml) + **CHANGELOG 자동 생성** (spec ID 포함) + **스펙 상태 → "implemented"** → 즉시 Step 4
4. **git 트레일러 생성** (Confidence + Scope-risk 자동 계산) → 즉시 Step 5
5. **커밋 그룹화 → 최종 검증 게이트 → push → PR 생성** (force push 절대 금지)

> 📎 [Reference](references/code-ship-reference.md)
