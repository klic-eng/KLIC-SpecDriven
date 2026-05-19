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


## Overview

실험 히스토리를 요약한 보고서를 생성한다.
`SponteReport` 구조체를 기반으로 점수 추이, KEEP/DISCARD/CRASH 분포, 효율 지표, 핵심 학습(memory.md)을 포함.

> 📎 [Reference](references/sponte-report-reference.md)
