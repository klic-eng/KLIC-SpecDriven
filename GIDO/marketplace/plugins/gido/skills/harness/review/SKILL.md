---
name: gido:harness:review
description: GIDO harness 리뷰 - ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰
cli_command: gido harness review [scope]
category: harness
arguments:
  - name: scope
    description: 리뷰 범위 (sprint / experiment / all)
    required: false
    type: string
examples:
  - command: gido harness review
    description: 최근 작업 종합 리뷰
  - command: gido harness review experiment
    description: Sponte 실험 결과 리뷰
related:
  - gido:harness:coord
  - gido:sponte:report
---

# GIDO harness 리뷰 - ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰

## Overview

ratio와 sponte 패턴으로 반복 이슈, 패턴, 실험 결과를 리뷰한다.

## 출력

- 반복 이슈 패턴 분석
- 실험 결과 요약 (성공/실패 비율)
- 개선 권장 사항
- 다음 스프린트 제안
