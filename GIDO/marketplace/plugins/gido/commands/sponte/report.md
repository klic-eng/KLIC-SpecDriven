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

> 📎 [Reference](references/sponte-report-reference.md)
