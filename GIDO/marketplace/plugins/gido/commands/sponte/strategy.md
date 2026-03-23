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

# /gido:sponte:strategy - Sponte Strategy Cycle

## Overview

Contra -> Radix 전략 사이클을 수동으로 1회 실행한다.
실험 결과를 분석하여 전략 방향을 의심하고(Contra), 전략을 재설계한다(Radix).

## Strategy Cycle

```
1. Contra: experiment_results.jsonl 분석 + 효율 지표 + 수렴 판정 + Risk Catalogue
2. Radix: Risk Catalogue 기반 전략 변경 제안 (목표 OR 가중치 OR 범위 OR 메트릭 재정의, 택 1)
3. Rust: strategy/program.md 갱신 (Option D 시 eval/metric_definition.toml도 갱신)
4. Rust: strategy_log.jsonl + strategy_results.jsonl 기록
5. session.md 전략 라운드 기록
```

## Radix Meta Agent 권한 (Hyperagents 패턴)

Radix는 4가지 옵션 중 하나를 선택한다:
- **Option A**: program.md 목표 변경
- **Option B**: 메트릭 가중치 조정
- **Option C**: 수정 범위 변경
- **Option D**: eval/metric_definition.toml 수정 (Meta Agent 권한)
  - keep_threshold, extract_pattern, crash_pattern, timeout만 수정 가능
  - meta_eval/ (Level 0)은 절대 수정 금지

## Lateral Thinking Mode

전략 3회 연속 정체 시 Contra가 자동으로 lateral thinking 모드로 전환:
- Contrarian, Hacker, Simplifier, Researcher, Architect 5관점 탈출 전략 제시
- Radix가 가장 유망한 1개를 선택하여 전략 재설계

## Hard Cap

전략 10회 연속 미개선 시 자동 일시정지 + 사용자 보고.
사용자가 새 방향을 지시하면 재개, 아니면 현재 최고 상태로 종료.
