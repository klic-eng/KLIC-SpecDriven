---
name: gido:sponte:strategy
description: Sponte 전략 사이클 수동 실행 - Contra(의심) -> Radix(재설계) 1회
cli_command: gido sponte strategy --track <spec|code>
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
examples:
  - command: gido sponte strategy --track code
    description: 코드 트랙 전략 사이클 1회 실행
  - command: gido sponte strategy --track spec
    description: 스펙 트랙 전략 사이클 1회 실행
related:
  - gido:sponte:run
  - gido:sponte:status
  - gido:sponte:report
---

# Sponte 전략 사이클 수동 실행 - Contra(의심) -> Radix(재설계) 1회


## 실행 규칙

**5단계를 중단 없이 순서대로 실행한다.** 각 단계 사이에 사용자 입력을 기다리지 않는다.

## Strategy Cycle Flow

```
1. Contra → 즉시 2
2. Radix → 즉시 3
3. goal.md 갱신 → 즉시 4
4. 로그 기록 → 즉시 5
5. session.md 기록 → 완료 보고
```

1. **Contra**: `experiments.jsonl` 분석 + 효율 지표(reasoning_quality, wasted_attempts, belief_changes) + 수렴 판정 + Risk Catalogue 생성
2. **Radix**: Risk Catalogue 기반 전략 변경 제안 (Option A|B|C|D 중 1개 선택)
3. **goal.md 갱신** (Option D 선택 시 `.gido/sponte/<track>/metric.toml`도 갱신)
4. **로그 기록**: `strategy_log.jsonl` + `strategy_results.jsonl`
5. **session.md** 전략 라운드 기록

## Overview

Contra → Radix 전략 사이클을 수동으로 1회 실행한다.
실험 결과를 분석하여 전략 방향을 의심하고(Contra), 전략을 재설계한다(Radix).

> 📎 [Reference](references/sponte-strategy-reference.md)
