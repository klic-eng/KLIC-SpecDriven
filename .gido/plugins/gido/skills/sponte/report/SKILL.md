---
name: gido:sponte:report
description: Sponte 실험 히스토리 보고서 생성
cli_command: gido sponte report [--track <spec|code>]
category: sponte
arguments:
  - name: --track
    description: "트랙 선택 (생략 시 양 트랙)"
    required: false
    type: string
examples:
  - command: gido sponte report
    description: 양 트랙 전체 보고서
  - command: gido sponte report --track spec
    description: 스펙 트랙만 보고서
  - command: gido sponte report --track code
    description: 코드 트랙만 보고서
related:
  - gido:sponte:status
  - gido:sponte:run
  - gido:sponte:strategy
---

# /gido:sponte:report - Sponte Report

## Overview

실험 히스토리를 요약한 보고서를 생성한다.
`SponteReport` 구조체를 기반으로 점수 추이, KEEP/DISCARD/CRASH 분포, 효율 지표, 핵심 학습(memory.md)을 포함.

## 요구사항 (EARS + RFC 2119)

### Summary 섹션

🟢 **[G-SFR-REPORT-001]** MVP
WHEN 보고서를 생성하면,
시스템은 다음 요약 정보를 **MUST** 포함한다:
- Track 이름 (`SponteReport.track`)
- 총 라운드 수 (`SponteReport.total_rounds`)
- 최고 점수 (`SponteReport.best_score`)
- Confirmed 사실 수 (`SponteReport.confirmed_count`)
- Rejected 가설 수 (`SponteReport.rejected_count`)

🟢 **[G-SFR-REPORT-002]** MVP
WHEN 보고서를 생성하면,
시스템은 KEEP/DISCARD/CRASH 판정 분포를 **MUST** 계산하여 표시한다.
판정은 `ExperimentResult.status` 필드 (Verdict enum)에서 집계한다.

### Score Trend 섹션

🟢 **[G-SFR-REPORT-003]** MVP
WHEN 실험 결과가 2건 이상이면,
시스템은 라운드별 `metric_value` 추이를 **MUST** 표시한다.

### Efficiency Metrics 섹션

🔵 **[G-SFR-REPORT-004]** Core
WHEN 보고서를 생성하면,
시스템은 다음 효율 지표를 **SHOULD** 포함한다:
- `reasoning_quality` 평균 및 추이 (experiments.jsonl의 각 레코드)
- `wasted_attempts` 총합 (Bad Patterns 중복 실험 횟수)
- `belief_changes` 평균 (라운드당 memory.md 갱신 항목 수)

### Key Learnings 섹션

🔵 **[G-SFR-REPORT-005]** Core
WHEN 보고서를 생성하면,
시스템은 memory.md에서 다음을 **SHOULD** 추출한다:
- Confirmed Facts (상위 5개)
- Bad Patterns (전체)
- Useful Patterns (전체)

### Strategy History 섹션

🔵 **[G-SFR-REPORT-006]** Core
WHEN 전략 사이클이 1회 이상 수행되었으면,
시스템은 다음을 **SHOULD** 포함한다:
- 전략 라운드별 변경 내역
- Contra 수렴 판정 이력
- Radix 제안 이력

### Guard Snapshots

🟡 **[G-SFR-REPORT-007]** Product
IF 실험 결과에 `guard_results`가 존재하면,
시스템은 가드 통과/실패 분포를 **MAY** 표시한다.
`GuardSnapshot` 구조체: `{ name, value, passed }`.

## experiments.jsonl 필드 참조

보고서는 `ExperimentResult` 구조체의 다음 필드를 사용한다:

| 필드 | 타입 | 설명 |
|------|------|------|
| `experiment_id` | String | 실험 고유 ID |
| `track` | String | 트랙명 (spec/code) |
| `timestamp` | String | 실험 시각 |
| `description` | String | 실험 설명 |
| `metric_value` | f64 | 측정된 메트릭 값 |
| `status` | Verdict | 판정 (KEEP/DISCARD/CRASH) |
| `commit_hash` | String | Git 커밋 해시 |
| `reasoning_quality` | f64 | 추론 품질 (0.0~1.0, [RN] 태그 참조율) |
| `wasted_attempts` | u32 | Bad Patterns 중복 횟수 |
| `belief_changes` | u32 | 해당 라운드 memory.md 갱신 수 |
| `changes` | Option<Vec<SpecChange>> | 스펙 변경 내역 (spec 트랙) |
| `guard_results` | Option<Vec<GuardSnapshot>> | 가드 스냅샷 |

## Report Contents

### Summary
- 총 라운드 수, KEEP/DISCARD/CRASH 분포
- 최고 점수 + 달성 라운드
- 전략 사이클 횟수

### Score Trend
- 라운드별 메트릭 값 추이

### Efficiency Metrics
- reasoning_quality 평균 + 추이
- wasted_attempts 총합
- belief_changes 평균

### Key Learnings (memory.md)
- Confirmed Facts (상위 5개)
- Bad Patterns (전체)
- Useful Patterns (전체)

### Strategy History
- 전략 라운드별 변경 내역
- Contra 수렴 판정 이력
- Radix 제안 이력

## 참조 파일

| 파일 | 경로 | 설명 |
|------|------|------|
| session.md | `.gido/sponte/{track}/session.md` | 세션 상태 |
| memory.md | `.gido/sponte/{track}/memory.md` | 학습된 지식 |
| goal.md | `.gido/sponte/{track}/goal.md` | 목표 정의 |
| experiments.jsonl | `.gido/sponte/{track}/experiments.jsonl` | 실험 결과 로그 |
