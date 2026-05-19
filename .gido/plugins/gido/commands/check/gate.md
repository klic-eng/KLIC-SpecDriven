---
name: gido:check:gate
description: CI/CD 품질 게이트 통과 여부 검사
cli_command: gido check gate check [options]
category: check
arguments:
  - name: --path
    description: 검사 대상 경로 (기본값 현재 디렉토리)
    required: false
    type: string
  - name: --strict
    description: 엄격 모드로 품질 게이트 실행
    required: false
    type: boolean
  - name: --min-trust
    description: 최소 TRUST 점수 임계값
    required: false
    type: number
  - name: --min-coverage
    description: 최소 테스트 커버리지 임계값
    required: false
    type: number
  - name: --max-critical
    description: 허용할 최대 critical 위반 수
    required: false
    type: number
  - name: --max-high
    description: 허용할 최대 high 위반 수
    required: false
    type: number
  - name: --json
    description: 결과를 JSON으로 출력
    required: false
    type: boolean
  - name: --continue-on-fail
    description: 게이트 실패 시에도 프로세스 종료 코드를 0으로 유지
    required: false
    type: boolean
examples:
  - command: gido check gate check
    description: 기본 품질 게이트 실행
  - command: gido check gate check --strict --min-trust 0.8
    description: 엄격 모드와 최소 TRUST 점수로 검사
  - command: gido check gate check --path GIDO/src --json
    description: 특정 경로를 JSON 출력으로 검사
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

Rust CLI의 `gido check gate check` 명령으로 품질 게이트를 실행한다. TRUST 점수, 커버리지, critical/high 위반 수를 기준으로 자동화 파이프라인에서 PASS/FAIL을 판단한다.

**Core principle**: No merge without passing all gates. Quality gates protect production.

## When to Use

- In CI/CD pipeline (pre-merge)
- Before creating pull request
- Automated quality enforcement

> 📎 [Check Gate (Reference)](../../skills/check/gate/references/check-gate-reference.md)

## Steps

이 스킬은 Rust CLI `gido check gate check` 명령에 위임한다. CLI가 품질 게이트를 통합 실행하므로 AI는 개별 검사 명령을 임의로 중복 실행하지 않는다.

1. CLI 실행: `gido check gate check [--path <path>] [--strict] [--min-trust <n>] [--min-coverage <n>] [--max-critical <n>] [--max-high <n>] [--json] [--continue-on-fail]`
2. CLI 내부 동작 (참고용 — AI는 직접 재구현 금지):
   - TRUST 점수 확인
   - 테스트 커버리지 확인
   - critical/high 위반 수 확인
   - 품질 게이트 실패 항목 구조화
3. 결과 파싱: PASS → 다음 단계 허용 | FAIL → 미통과 항목 목록을 사용자에게 출력
4. 종료 코드 처리: 0 = PASS, 1 = FAIL (`--continue-on-fail` 사용 시 실패해도 0 유지)

## Tips

- **Use --strict**: CI/CD에서는 엄격 모드로 기준을 강화한다.
- **Set thresholds explicitly**: 프로젝트 기준에 맞춰 `--min-trust`, `--min-coverage`, `--max-critical`, `--max-high`를 명시한다.
- **Use --json for automation**: 파이프라인에서는 `--json`으로 결과를 파싱한다.
- **Fix failures fast**: Gate failures block progress.

> 📎 [Troubleshooting](../../skills/check/gate/references/troubleshooting.md)

> 📎 [Exit Codes](../../skills/check/gate/references/exit-codes.md)
