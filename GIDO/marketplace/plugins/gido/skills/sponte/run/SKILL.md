---
name: sponte:run
description: Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행
cli_command: gido sponte run --track <spec|code> [--rounds N] [--strategy]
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
examples:
  - command: gido sponte run --track code
    description: 코드 트랙 실험 사이클 (무한 루프)
  - command: gido sponte run --track spec --rounds 10
    description: 스펙 트랙 10라운드만 실행
  - command: gido sponte run --track code --strategy
    description: 코드 트랙 실험 + 전략 자동 전환
related:
  - gido:sponte:setup
  - gido:sponte:strategy
  - gido:sponte:resume
  - gido:sponte:status
---

# /gido:sponte:run - Sponte Experiment Cycle

## Overview

Ratio -> Corpus -> metric -> Veritas -> Belief Update 실험 사이클을 시작한다.
`--strategy` 플래그로 전략 사이클 자동 전환을 활성화할 수 있다.

## Experiment Rules

실험 루프는 무작정 반복하지 않는다.
각 라운드는 가설, 구현, 측정, 판정, 학습 업데이트가 분리되어야 하며, 실패 이유가 기록되지 않은 재시도는 허용하지 않는다.

## Experiment Cycle

```
1. Ratio: mem.md 읽기 (Strategy Skills 우선 참조) -> Retrieval Reasoning -> 가설 1개
2. Corpus: program.md 지정 파일에서 가설 구현 + git commit
3. Rust: metric_command 실행 -> run.log
4. Veritas (Rust): KEEP/DISCARD/CRASH 판정
4b. DISCARD/CRASH: git reset --hard HEAD~1
5. Ratio: Belief Update -> mem.md 갱신 + Strategy Skills 추출 (KEEP 시 재사용 가능한 전략 패턴)
6. Rust: experiment_results.jsonl 기록
7. session.md 라운드 기록 갱신
-> 1로 (NEVER STOP)
```

## Failure-Aware Retry

실패 후 재시도할 때는 반드시 이전 실패 원인과 이번 시도의 차이를 명시한다.
실패 이유 설명 없이 동일한 접근을 반복하는 것은 금지한다.

## NEVER STOP Principle

`--rounds`를 지정하지 않으면 사용자가 Ctrl+C로 중단할 때까지 무한 루프.
중단 후 `gido sponte resume`으로 이어받기 가능.

## Lens Separation

병렬 실험 또는 다중 에이전트 실행 시, 각 워커는 가능한 한 서로 다른 관점 또는 전략 가설을 사용해야 한다.
같은 프레임워크를 반복 적용한 다수결은 의미 있는 합의로 간주하지 않는다.

## Strategy Auto-Switch

`--strategy` 플래그 사용 시:
- 기본 30회마다 자동으로 전략 사이클 실행
- Contra 조기 호출 조건 충족 시에도 자동 전환
- 전략 Hard Cap (10회 연속 미개선) 도달 시 일시정지 + 보고

## Output Format

각 실험 라운드 보고는 다음 순서를 따른다:

1. **Evidence** — 어떤 가설을 실행했고, 어떤 측정 결과가 나왔는지
2. **Rebuttal / Failure Analysis** — 왜 실패했는지, 이 결과가 우연일 가능성은 없는지, 무엇이 불확실한지
3. **Conclusion** — KEEP, DISCARD, CRASH 중 판정과 다음 전략 방향
