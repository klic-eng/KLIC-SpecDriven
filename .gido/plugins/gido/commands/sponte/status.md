---
name: gido:sponte:status
description: Sponte 양 트랙 현재 상태 요약
cli_command: gido sponte status
category: sponte
arguments: []
examples:
  - command: gido sponte status
    description: spec + code 양 트랙 현재 상태 출력
related:
  - gido:sponte:run
  - gido:sponte:report
  - gido:sponte:resume
---

# /gido:sponte:status - Sponte Status


## Output

```
Sponte Status
=============

spec track:
  Round: 15 / Strategy Round: 1
  Best Score: 83.2
  Last Verdict: KEEP (+2.1)
  memory.md: 8 confirmed, 3 rejected, 2 bad patterns
  Efficiency: reasoning_quality=0.72, wasted=1, belief_changes=3
  Session: active (started 2h ago)

code track:
  Round: 42 / Strategy Round: 2
  Best Score: 0.35s
  Last Verdict: DISCARD (-0.02s)
  memory.md: 12 confirmed, 7 rejected, 4 bad patterns
  Efficiency: reasoning_quality=0.85, wasted=0, belief_changes=2
  Session: paused (hard cap reached)

Cross-Track:
  Insights: 3 total
  Latest: "spec 트랙에서 발견: [R12] 모듈 분리 패턴이 성능에 영향"
```

## Fields

| Field | Source | Description |
|-------|--------|-------------|
| Round | `Session.experiments.len()` | 현재 실험 라운드 번호 |
| Strategy Round | `Session.current_strategy_round` | 전략 사이클 횟수 |
| Best Score | `Session.best_score` | 전체 세션 최고 점수 |
| Last Verdict | 직전 `ExperimentRecord.status` | 직전 라운드 판정 + delta |
| memory.md | `Memory` 구조체 | 누적 학습 요약 (confirmed_facts, rejected_hypotheses, bad_patterns) |
| Efficiency | `efficiency.rs` | reasoning_quality avg, wasted_attempts, belief_changes |
| Session | `session.md` 파일 존재 여부 | active / paused / not configured |
| Cross-Track | `cross_track.rs` / `insights.jsonl` | 양 트랙 간 공유 인사이트 |


## Overview

spec 트랙과 code 트랙의 현재 상태를 요약하여 출력한다.
세션이 없는 트랙은 "미설정"으로 표시.

> 📎 [Reference](references/sponte-status-reference.md)
