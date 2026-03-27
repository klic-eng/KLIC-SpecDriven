---
name: gido:sponte:resume
description: Sponte 세션 이어받기 - session.md + memory.md에서 상태를 복원하여 실험 사이클 재개
cli_command: gido sponte resume --track <spec|code>
category: sponte
arguments:
  - name: --track
    description: "트랙 선택: spec 또는 code"
    required: true
    type: string
examples:
  - command: gido sponte resume --track code
    description: 코드 트랙 세션 이어받기
  - command: gido sponte resume --track spec
    description: 스펙 트랙 세션 이어받기
related:
  - gido:sponte:run
  - gido:sponte:status
  - gido:sponte:strategy
---

# /gido:sponte:resume - Sponte Session Resume

## Overview

이전 세션을 이어받아 실험 사이클을 재개한다.
session.md와 memory.md만 있으면 **누구든** (다른 Claude 인스턴스도) 이어받기 가능.

## 요구사항 (EARS + RFC 2119)

### Session State Restoration

🟢 **[G-SFR-RESUME-001]** MVP
WHEN `gido sponte resume --track <track>` 을 실행하면,
시스템은 `.gido/sponte/<track>-<target>/session.md` 를 파싱하여
`Session` 구조체(target, track, started_at, current_strategy_round, best_score, current_strategy, experiments, next_candidates)를 **MUST** 복원한다.

🟢 **[G-SFR-RESUME-002]** MVP
WHEN session.md 파싱이 성공하면,
시스템은 `current_strategy_round`, `best_score`, `current_strategy` 필드를 **MUST** 복원하여
다음 라운드부터 정확히 이어받기를 보장한다.

🟢 **[G-SFR-RESUME-003]** MVP
WHEN 세션을 이어받으면,
시스템은 `.gido/sponte/<track>-<target>/memory.md` 를 `Memory::load()` 로 파싱하여
누적 학습(Confirmed Facts, Active Hypotheses, Rejected Hypotheses, Bad Patterns, Useful Patterns, Open Questions, Strategy Skills)을 **MUST** 복원한다.

🟢 **[G-SFR-RESUME-004]** MVP
WHEN memory.md 의 각 섹션 항목에 `[RN]` 라운드 태그가 포함되어 있으면,
시스템은 해당 태그를 보존하여 학습 이력의 시간적 맥락을 **MUST** 유지한다.

### Experiment History Restoration

🟢 **[G-SFR-RESUME-005]** MVP
WHEN session.md 에 `### Experiment <id>` 블록이 존재하면,
시스템은 각 블록에서 `score_before`, `score_after`, `status`(KEEP/DISCARD), `description`, `retrieval_reasoning`, `belief_update` 를 파싱하여
`ExperimentRecord` 벡터를 **MUST** 복원한다.

🔵 **[G-SFR-RESUME-006]** Core
IF session.md 에 `## 다음 시도 후보` 섹션이 존재하면,
시스템은 `next_candidates` 리스트를 **SHOULD** 복원하여 중단 시점의 계획을 이어받는다.

### Resilience State Restoration

🔵 **[G-SFR-RESUME-007]** Core
WHEN 세션을 이어받으면,
시스템은 실험 기록의 연속 비개선(DISCARD) 횟수를 역산하여
`StrategyHealth.consecutive_no_improvement` 카운터를 **SHOULD** 복원한다.

🔵 **[G-SFR-RESUME-008]** Core
IF `consecutive_no_improvement >= 3` 이면,
시스템은 `StrategyHealth.lateral_thinking_triggered` 를 `true` 로 **SHOULD** 설정하여
Lateral Thinking 모드를 자동 활성화한다.

🔵 **[G-SFR-RESUME-009]** Core
IF `consecutive_no_improvement >= 10` 이면,
시스템은 `StrategyHealth.should_pause()` 를 `true` 로 판정하여
전략 일시 중지(hard cap)를 **SHOULD** 적용한다.

### Error Handling

🟢 **[G-SFR-RESUME-010]** MVP
IF session.md 또는 memory.md 파일이 존재하지 않으면,
시스템은 명확한 에러 메시지를 출력하고 `gido sponte setup` 안내를 **MUST** 제공한다.

🟡 **[G-SFR-RESUME-011]** Product
IF session.md 파싱 중 필드가 누락되면,
시스템은 안전한 기본값(track="code", strategy_round=0, current_strategy="초기")을 **SHOULD** 적용하여
부분 복원을 시도한다.

## Resume Process

1. **session.md 파싱** -> `Session::load()` 로 현재 라운드, 전략 라운드, 최고 점수, 실험 기록 복원
2. **memory.md 로드** -> `Memory::load()` 로 누적 학습 7개 섹션 복원
3. **StrategyHealth 재구성** -> 실험 기록에서 연속 비개선 횟수 역산, lateral thinking 상태 복원
4. **실험 사이클 재개** -> 복원된 `current_strategy_round + 1` 라운드부터 Ratio->Corpus->Veritas 루프 시작

## Session Persistence Files

| 파일 | Rust 구조체 | 역할 |
|------|------------|------|
| `session.md` | `Session` | 라운드 기록, 전략 상태, best_score, 실험 기록, 다음 시도 후보 |
| `memory.md` | `Memory` | 누적 학습 (Confirmed Facts, Active/Rejected Hypotheses, Bad/Useful Patterns, Open Questions, Strategy Skills) |
| `goal.md` | - | 실험 목표 정의 (읽기 전용, resume 시 변경 없음) |
| `metric.toml` | - | 메트릭 정의 (읽기 전용, resume 시 변경 없음) |

## Session.md Parsed Fields

```
## 대상: <target>           -> Session.target
## 트랙: <track>            -> Session.track
## 시작: <rfc3339>          -> Session.started_at
- 현재 전략 라운드: <u32>   -> Session.current_strategy_round
- 최고 점수: <f64|->        -> Session.best_score
- 현재 전략: <string>       -> Session.current_strategy
### Experiment <id>         -> Session.experiments (Vec<ExperimentRecord>)
## 다음 시도 후보            -> Session.next_candidates
```

## Memory.md Parsed Sections

```
## Confirmed Facts          -> Memory.confirmed_facts
## Active Hypotheses        -> Memory.active_hypotheses
## Rejected Hypotheses      -> Memory.rejected_hypotheses
## Bad Patterns             -> Memory.bad_patterns
## Useful Patterns          -> Memory.useful_patterns
## Open Questions           -> Memory.open_questions
## Strategy Skills          -> Memory.strategy_skills
```

## StrategyHealth Resilience

resume 시 실험 기록에서 `StrategyHealth` 를 재구성:

| 조건 | 동작 |
|------|------|
| `consecutive_no_improvement >= 3` | Lateral Thinking 모드 활성화 (탐색 범위 확대) |
| `consecutive_no_improvement >= 10` | 전략 일시 중지 (hard cap, should_pause) |
| 개선 발생 (KEEP) | 카운터 리셋, `last_improvement_round` 갱신 |

중단(Ctrl+C) 후에도 session.md + memory.md 가 자동 저장되어 있으므로 안전하게 이어받기 가능.
