---
name: gido:check:gate
description: CI/CD 품질 게이트 통과 여부 검사
cli_command: gido check gate [options]
category: check
arguments:
  - name: --tier
    description: Target tier (mvp, core, product, all)
    required: false
    type: string
  - name: --block
    description: Fail-fast mode (block on any failure)
    required: false
    type: boolean
  - name: --coverage
    description: Minimum coverage threshold (default: 80)
    required: false
    type: number
  - name: --skip-tests
    description: Skip test execution (check coverage only)
    required: false
    type: boolean
examples:
  - command: gido check gate
    description: Run all quality gates
  - command: gido check gate --tier mvp --block
    description: MVP gate with fail-fast
  - command: gido check gate --coverage 90
    description: Require 90% coverage
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:harness:verify
workflows:
  - name: "CI/CD Quality Gate"
    steps:
      - gido:check:gate
      - (pass) → Build & Deploy
      - (fail) → Block merge
---

# CI/CD 품질 게이트 통과 여부 검사

## Overview

Execute CI/CD quality gates to ensure code meets all standards before merge. Provides pass/fail results for automated pipelines.

**Core principle**: No merge without passing all gates. Quality gates protect production.

## When to Use
- In CI/CD pipeline (pre-merge)
- Before creating pull request
- Automated quality enforcement

> 📎 [Check Gate (Reference)](references/check-gate-reference.md)

## Steps

이 스킬은 Rust CLI `gido check gate` 단일 명령에 위임한다. CLI가 아래 항목을 통합 실행하므로 **개별 명령(cargo test 등)을 별도 실행하지 않는다** (이중 실행 방지).

1. CLI 실행: `gido check gate [--tier <t>] [--coverage <n>] [--block]`
2. CLI 내부 동작 (참고용 — AI는 직접 실행 금지):
   - tasks.md 완료 여부 확인
   - 테스트 실행 + 린트 실행 + 커버리지 측정
   - K-SPEC-001 준수 검사
3. 결과 파싱: ALL_PASS → 다음 단계 허용 | BLOCKED → 미통과 항목 목록을 사용자에게 출력
4. 종료 코드 처리: 0 = PASS, 1 = FAIL (`--block` 모드 시 즉시 중단)

## Tips

- **Use --block**: For CI/CD, always use fail-fast mode
- **Start with MVP**: MVP tier is fastest, catches critical issues
- **Monitor Coverage**: Keep coverage above threshold
- **Fix Failures Fast**: Gate failures block progress
- **Custom Thresholds**: Adjust `--coverage` for project needs

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
