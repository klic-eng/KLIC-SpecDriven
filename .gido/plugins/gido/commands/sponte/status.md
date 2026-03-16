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

## Overview

spec 트랙과 code 트랙의 현재 상태를 요약하여 출력한다.
세션이 없는 트랙은 "미설정"으로 표시.

## Output

```
Sponte Status
=============

spec track:
  Round: 15 / Strategy Round: 1
  Best Score: 83.2
  Last Verdict: KEEP (+2.1)
  mem.md: 8 confirmed, 3 rejected, 2 bad patterns
  Session: active (started 2h ago)

code track:
  Round: 42 / Strategy Round: 2
  Best Score: 0.35s
  Last Verdict: DISCARD (-0.02s)
  mem.md: 12 confirmed, 7 rejected, 4 bad patterns
  Session: paused (hard cap reached)
```

## Fields

| Field | Description |
|-------|-------------|
| Round | 현재 실험 라운드 번호 |
| Strategy Round | 전략 사이클 횟수 |
| Best Score | 전체 세션 최고 점수 |
| Last Verdict | 직전 라운드 판정 + delta |
| mem.md | 누적 학습 요약 |
| Session | active / paused / not configured |
