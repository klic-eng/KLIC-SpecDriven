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

# Sponte 세션 이어받기 - session.md + memory.md에서 상태를 복원하여 실험 사이클 재개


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


## Overview

이전 세션을 이어받아 실험 사이클을 재개한다.
session.md와 memory.md만 있으면 **누구든** (다른 Claude 인스턴스도) 이어받기 가능.

> 📎 [Reference](references/sponte-resume-reference.md)
