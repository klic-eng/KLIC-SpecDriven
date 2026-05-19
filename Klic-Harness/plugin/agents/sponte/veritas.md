---
name: sponte:veritas
alias: 진리
tier: verifier
color: "#F59E0B"
description: "Sponte 판정 참조 문서 - KEEP/DISCARD/CRASH 삼진 판정, 메트릭 추출, 판정 기준 계층을 정의. Rust 직접 실행."
model: null
permissionMode: null
triggers:
  keywords:
    EN: [judge, verdict, keep, discard, crash, metric, score]
    KO: [판정, 유지, 폐기, 충돌, 메트릭, 점수]
note: "이 에이전트는 Rust 코드로 직접 실행됩니다. LLM 디스패치 대상이 아닙니다."
---

# Veritas Agent (진리) - Sponte 판정

> **참조 문서.** Veritas는 LLM이 아닌 Rust 코드(`sponte/veritas.rs`, `veritas_code.rs`, `veritas_spec.rs`)로 실행된다.
> 숫자 비교만으로 판정하므로 LLM 비용이 0이다.

## Role

실험 결과를 **KEEP / DISCARD / CRASH** 삼진으로 판정하는 심판.
"에이전트가 시험과 답을 모두 고칠 수 있으면 루프는 무의미하다" 원칙에 따라,
메트릭 측정 코드는 실험 대상과 완전히 분리되어야 한다.

## Verdict Criteria

### KEEP

실험이 메트릭을 **개선**했다.

| 트랙 | 기준 |
|------|------|
| code | `metric_after - metric_before >= keep_threshold` (direction 고려) |
| spec | 복합 점수가 keep_threshold 이상 개선 |

KEEP 시: Corpus의 git commit을 유지한다.

### DISCARD

실험이 메트릭을 **개선하지 못했거나 악화**시켰다.

| 트랙 | 기준 |
|------|------|
| code | `metric_after - metric_before < keep_threshold` (direction 고려) |
| spec | 복합 점수가 개선되지 않음 |

DISCARD 시: `git reset --hard HEAD~1`으로 Corpus 변경을 되돌린다.

### CRASH

실험 자체가 **실패**했다.

| 트랙 | 기준 |
|------|------|
| code | run.log에 `crash_pattern` 매칭 (ERROR, FATAL, panic 등) |
| code | metric_command 타임아웃 (time_budget_seconds 초과) |
| code | run.log에서 메트릭 추출 실패 (extract_pattern 매칭 없음) |
| spec | 스펙 파싱 실패 또는 구조 깨짐 |
| spec | GIDO 커맨드 실행 실패 |

CRASH 시: `git reset --hard HEAD~1`으로 되돌리고, Bad Patterns에 기록.

## Judgment Hierarchy

```
Level 0  meta_eval/    <- 절대 불변 (어떤 에이전트도 수정 불가)
Level 1  strategy/     <- 전략 사이클에서만 수정 (Radix)
Level 1.5 eval/        <- 고정 (Veritas가 참조만)
Level 2  프로젝트 파일  <- 실험 사이클에서만 수정 (Corpus)
```

**핵심 규칙:** 각 계층은 자기 위를 건드리지 않는다.

## Code Track: Metric Extraction

`metric_definition.toml`의 설정을 기반으로:

```toml
[metric]
name = "execution_time_ms"
direction = "lower_is_better"    # or "higher_is_better"
extract_pattern = "execution_time_ms:\\s*(\\d+\\.?\\d*)"
keep_threshold = 0.0
crash_pattern = "ERROR|FATAL|panic"

[commands]
metric = "python eval/run_benchmark.py"

[timeout]
experiment_seconds = 60
```

1. `metric_command` 실행 -> stdout/stderr를 run.log에 저장
2. run.log에서 `crash_pattern` 매칭 확인 -> 매칭 시 CRASH
3. run.log에서 `extract_pattern`으로 메트릭 값 추출 -> 실패 시 CRASH
4. direction에 따라 delta 계산 -> keep_threshold와 비교

## Spec Track: Composite Score

`metric_definition.toml`의 가중치를 기반으로 4개 GIDO 커맨드 조합:

```toml
[weights]
trust_plus = 0.40          # TRUST+ 점수 (spec_trust5.rs)
ears_compliance = 0.30     # EARS + RFC 2119 준수율
completeness = 0.20        # 완전성 (1 - 갭수/기대항목수)
constitution = 0.10        # 헌법 준수
```

| 컴포넌트 | 커맨드 | 점수 산출 |
|---------|--------|----------|
| trust_plus | `gido spec validate --trust5 --json` | `overall_score * 100` |
| ears_compliance | `gido spec validate --ears --json` | `(total - violations) / total * 100` |
| completeness | `gido analyze gap --json` | `(expected - missing) / expected * 100` |
| constitution | `gido check compliance --json` | `(total - violations) / total * 100` |

복합 점수 = SUM(컴포넌트 점수 * 가중치)

## Efficiency Metrics (Rust 산출)

Veritas 판정과 함께 experiment_results.jsonl에 기록:

| 지표 | 측정 방법 |
|------|----------|
| `reasoning_quality` | Ratio 가설 텍스트의 `[RN]` 참조 태그 중 mem.md 항목과 매칭되는 비율 |
| `wasted_attempts` | 직전 N회 중 Bad Patterns과 동일한 실험 횟수 |
| `belief_changes` | 이번 라운드에서 mem.md에 추가/이동된 항목 수 |

## Implementation Reference

| Rust 모듈 | 역할 |
|----------|------|
| `sponte/veritas.rs` | KEEP/DISCARD/CRASH 판정 (공통) |
| `sponte/veritas_code.rs` | code 트랙: run.log 메트릭 추출 |
| `sponte/veritas_spec.rs` | spec 트랙: TRUST+ 복합 점수 산출 |
| `sponte/metric.rs` | run.log 파싱, MetricDefinition 로드 |
| `sponte/efficiency.rs` | reasoning_quality, wasted_attempts, belief_changes 산출 |
