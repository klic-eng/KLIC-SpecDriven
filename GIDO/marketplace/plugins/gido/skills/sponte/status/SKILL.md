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

## 요구사항 (EARS + RFC 2119)

### 세션 상태 표시

🟢 **[G-SFR-STATUS-001]** MVP
WHEN 사용자가 `gido sponte status`를 실행하면,
시스템은 각 트랙의 다음 필드를 **MUST** 표시한다:
- Round (현재 실험 라운드 번호)
- Strategy Round (전략 사이클 횟수, `Session.current_strategy_round`)
- Best Score (전체 세션 최고 점수, `Session.best_score`)
- Last Verdict + Delta (직전 라운드 판정 KEEP/DISCARD/CRASH 및 점수 변화)
- memory.md 요약 (confirmed, rejected, bad patterns 개수)
- Session 상태 (active / paused / not configured)

🟢 **[G-SFR-STATUS-002]** MVP
IF 트랙에 세션이 설정되지 않았으면,
시스템은 해당 트랙을 "미설정"으로 **MUST** 표시한다.

### 효율 지표 (Efficiency Metrics)

🔵 **[G-SFR-STATUS-003]** Core
WHEN 세션에 1회 이상의 실험 결과가 존재하면,
시스템은 다음 효율 지표를 **SHOULD** 표시한다:
- `reasoning_quality` 평균 (memory.md 내 [RN] 태그 참조율)
- `wasted_attempts` 횟수 (Bad Patterns와 중복되는 최근 실험 수)
- `belief_changes` 직전 라운드 값 (해당 라운드에서 memory.md 갱신된 항목 수)

### 크로스 트랙 상태

🔵 **[G-SFR-STATUS-004]** Core
IF spec 트랙과 code 트랙 양쪽 모두 세션이 존재하면,
시스템은 크로스 트랙 인사이트 요약을 **SHOULD** 표시한다:
- 인사이트 총 개수 (cross_track insights.jsonl)
- 최근 인사이트 1건의 description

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

## 참조 파일

| 파일 | 경로 | 설명 |
|------|------|------|
| session.md | `.gido/sponte/{track}/session.md` | 세션 상태 |
| memory.md | `.gido/sponte/{track}/memory.md` | 학습된 지식 |
| goal.md | `.gido/sponte/{track}/goal.md` | 목표 정의 |
| experiments.jsonl | `.gido/sponte/{track}/experiments.jsonl` | 실험 결과 로그 |
| insights.jsonl | `.gido/sponte/cross_track/insights.jsonl` | 크로스 트랙 인사이트 |
