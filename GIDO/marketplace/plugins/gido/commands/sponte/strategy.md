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

## 요구사항 (EARS + RFC 2119)

### Contra 분석

🟢 **[G-SFR-STRATEGY-001]** MVP
WHEN 전략 사이클이 시작되면,
Contra 에이전트는 experiment_results.jsonl + 효율 지표 + memory.md를 입력으로 **MUST** 수신한다.

🟢 **[G-SFR-STRATEGY-002]** MVP
WHEN Contra가 실험 결과를 분석하면,
수렴 판정(수렴|정체|발산), Pre-Mortem, Risk Catalogue, goal.md 문제점의 4가지 분석 결과를 **MUST** 출력한다.

🟢 **[G-SFR-STRATEGY-003]** MVP
WHEN Contra 분석이 완료되면,
Top 3 전략 리스크를 Handoff to Radix 섹션에 **MUST** 포함한다.

### 효율 지표 (Efficiency Metrics)

🟢 **[G-SFR-STRATEGY-004]** MVP
WHEN Contra가 효율 지표를 분석하면,
다음 3가지 메트릭을 **MUST** 평가한다:
- `reasoning_quality`: memory.md의 `[RN]` 태그 중 가설에서 참조된 비율 (0.0~1.0)
- `wasted_attempts`: Bad Patterns와 유사한 최근 실험 설명 횟수
- `belief_changes`: 특정 라운드에서 memory.md에 추가된 엔트리 수

### Radix 재설계

🟢 **[G-SFR-STRATEGY-005]** MVP
WHEN Radix가 Contra의 Risk Catalogue를 수신하면,
다음 4가지 옵션 중 정확히 1개를 **MUST** 선택한다:
- **Option A**: goal.md 목표 변경 (Before/After/Why)
- **Option B**: 메트릭 가중치 조정 (Before/After/Why)
- **Option C**: 수정 범위 변경 (Before/After/Why)
- **Option D**: metric.toml 수정 — Meta Agent 권한 (Before/After TOML/Why)

🟢 **[G-SFR-STRATEGY-006]** MVP
IF Option D가 선택되면,
수정 가능 항목은 `keep_threshold`, `extract_pattern`, `crash_pattern`, `timeout`으로 **MUST** 제한한다.

🔵 **[G-SFR-STRATEGY-007]** Core
WHEN Radix가 전략을 변경하면,
meta.toml (Level 0 Frozen)은 **MUST NOT** 수정한다.

### Lateral Thinking Mode

🟢 **[G-SFR-STRATEGY-008]** MVP
WHEN `StrategyHealth.consecutive_no_improvement >= 3` 이면,
Contra는 lateral thinking 모드를 **MUST** 활성화한다.

🟢 **[G-SFR-STRATEGY-009]** MVP
WHEN lateral thinking 모드가 활성화되면,
Contra는 일반 분석에 추가로 5가지 관점의 탈출 전략을 **MUST** 출력한다:

| 관점 | 핵심 질문 |
|------|----------|
| Contrarian | "현재 가정의 반대가 맞다면?" |
| Hacker | "어떤 제약이 실은 가짜인가?" |
| Simplifier | "가장 단순한 해법은?" |
| Researcher | "증거가 실제로 있는가?" |
| Architect | "처음부터 다시 설계한다면?" |

🟢 **[G-SFR-STRATEGY-010]** MVP
WHEN lateral thinking 출력이 완료되면,
Radix는 가장 유망한 1개 관점을 선택하여 전략을 **SHOULD** 재설계한다.

### Hard Cap

🟢 **[G-SFR-STRATEGY-011]** MVP
WHEN `StrategyHealth.consecutive_no_improvement >= 10` 이면,
시스템은 실험 루프를 **MUST** 일시정지하고 사용자에게 보고한다.

🟢 **[G-SFR-STRATEGY-012]** MVP
WHEN Hard Cap으로 일시정지된 후 사용자가 새 방향을 지시하면,
시스템은 `StrategyHealth`를 리셋하고 실험을 **MUST** 재개한다.

🔵 **[G-SFR-STRATEGY-013]** Core
IF 사용자가 새 방향을 지시하지 않으면,
시스템은 현재 최고 상태로 **SHOULD** 종료한다.

### 로깅

🟢 **[G-SFR-STRATEGY-014]** MVP
WHEN 전략 사이클이 완료되면,
시스템은 strategy_log.jsonl과 strategy_results.jsonl에 결과를 **MUST** 기록한다.

🟢 **[G-SFR-STRATEGY-015]** MVP
WHEN 전략 라운드가 완료되면,
session.md에 전략 라운드 기록을 **MUST** 추가한다.

## Strategy Cycle Flow

```
1. Contra: experiment_results.jsonl 분석 + 효율 지표(reasoning_quality, wasted_attempts, belief_changes) + 수렴 판정 + Risk Catalogue
2. Radix: Risk Catalogue 기반 전략 변경 제안 (Option A|B|C|D 택 1)
3. Rust: goal.md 갱신 (Option D 시 eval/metric.toml도 갱신)
4. Rust: strategy_log.jsonl + strategy_results.jsonl 기록
5. session.md 전략 라운드 기록
```

## Contra 4 Analysis Aspects

| # | 분석 항목 | 설명 |
|---|----------|------|
| 1 | 수렴 판정 | 수렴 / 정체 / 발산 중 하나 선택 + 근거 |
| 2 | Pre-Mortem | "이 전략을 계속하면 X 때문에 실패합니다" |
| 3 | Risk Catalogue | Risk / Severity / Evidence 테이블 |
| 4 | goal.md 문제점 | 목표 / 제약 / 힌트 각각의 문제 분석 |

## Radix 4 Options (택 1)

| Option | 대상 | 비고 |
|--------|------|------|
| A | goal.md 목표 변경 | 전략 방향 피벗 |
| B | 메트릭 가중치 조정 | 기존 메트릭 우선순위 변경 |
| C | 수정 범위 변경 | 실험 대상 파일/영역 조정 |
| D | metric.toml 수정 | Meta Agent 권한, `keep_threshold`/`extract_pattern`/`crash_pattern`/`timeout`만 수정 가능 |

> meta.toml (Level 0)은 절대 수정 금지.

## Lateral Thinking Mode

전략 3회 연속 정체(`consecutive_no_improvement >= 3`) 시 Contra가 자동으로 lateral thinking 모드로 전환:
- Contrarian, Hacker, Simplifier, Researcher, Architect 5관점 탈출 전략 제시
- Radix가 가장 유망한 1개를 선택하여 전략 재설계
- `lateral_thinking_triggered` 플래그는 `reset()` 호출 전까지 유지

## Hard Cap

전략 10회 연속 미개선(`consecutive_no_improvement >= 10`) 시 자동 일시정지 + 사용자 보고.
사용자가 새 방향을 지시하면 `StrategyHealth.reset()`으로 재개, 아니면 현재 최고 상태로 종료.

## Efficiency Metrics (Contra 입력)

| 메트릭 | 소스 | 설명 |
|--------|------|------|
| `reasoning_quality` | `efficiency.rs` | memory.md의 `[RN]` 태그 참조 비율. 가설이 기존 증거를 얼마나 활용하는지 측정 (0.0~1.0) |
| `wasted_attempts` | `efficiency.rs` | Bad Patterns와 유사한 최근 실험 설명 수. 동일 실패를 반복하는지 감지 |
| `belief_changes` | `efficiency.rs` | 특정 라운드에서 memory.md에 추가된 엔트리 수. 학습 속도 측정 |

## Strategy Health Tracking (`resilience.rs`)

```rust
pub struct StrategyHealth {
    pub consecutive_no_improvement: u32,    // 연속 미개선 횟수
    pub lateral_thinking_triggered: bool,   // lateral thinking 활성화 플래그
    pub last_improvement_round: Option<u32>, // 마지막 개선 라운드
}
```

- `should_lateral_think()`: `consecutive_no_improvement >= 3` 또는 `lateral_thinking_triggered`
- `should_pause()`: `consecutive_no_improvement >= 10`
- `record_result(improved, round)`: 개선 시 카운터 리셋, 미개선 시 증가
- `reset()`: 전체 상태 초기화

## File References

| 파일 | 용도 |
|------|------|
| `goal.md` | 전략 목표/제약/힌트 정의 (Radix Option A에서 수정) |
| `memory.md` | 학습 기억 — Confirmed Facts, Hypotheses, Bad Patterns 등 |
| `metric.toml` | 메트릭 정의 (Radix Option D에서 수정, Level 1.5) |
| `meta.toml` | 메타 평가 설정 (Level 0 Frozen, 수정 금지) |
| `session.md` | 세션 로그 — 전략 라운드 기록 포함 |
| `experiment_results.jsonl` | 실험 결과 (Contra 입력) |
| `strategy_log.jsonl` | 전략 사이클 로그 |
| `strategy_results.jsonl` | 전략 변경 결과 기록 |
