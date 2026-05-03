---
name: gido:sponte:run
description: Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행
cli_command: gido sponte run --track <spec|code> [--rounds N] [--strategy] [--parallel N]
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
  - name: --rounds
    description: 실행할 라운드 수 (생략 시 NEVER STOP)
    required: false
    type: number
  - name: --strategy
    description: 실험 + 전략 사이클 자동 전환 활성화
    required: false
    type: boolean
  - name: --parallel
    description: "병렬 워커 수 (2~4). 지정 시 N개 가설을 동시 실행, 최고 KEEP만 cherry-pick"
    required: false
    type: integer
examples:
  - command: gido sponte run --track code
    description: 코드 트랙 실험 사이클 (무한 루프)
  - command: gido sponte run --track spec --rounds 10
    description: 스펙 트랙 10라운드만 실행
  - command: gido sponte run --track code --strategy
    description: 코드 트랙 실험 + 전략 자동 전환
  - command: gido sponte run --track code --parallel 3
    description: 3개 워커 병렬 실험 (git worktree 격리)
related:
  - gido:sponte:setup
  - gido:sponte:strategy
  - gido:sponte:resume
  - gido:sponte:status
---

# /gido:sponte:run - Sponte Experiment Cycle

## Overview

Ratio -> Modus -> Corpus -> metric -> Veritas -> Belief Update 실험 사이클을 시작한다.
Modus는 가설을 무작위 적대적 관점에서 도전하여 품질을 검증한다.
`--strategy` 플래그로 전략 사이클 자동 전환을, `--parallel N`으로 병렬 실행을 활성화할 수 있다.

> 📎 [Reference](references/sponte-run-reference.md)
