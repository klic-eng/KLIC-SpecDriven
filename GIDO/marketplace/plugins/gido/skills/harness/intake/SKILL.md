---
name: gido:harness:intake
description: GIDO harness 요청 해석 - 사용자 요청을 작업 유형으로 정규화
cli_command: gido harness intake <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: gido harness intake "인증 기능 추가해줘"
    description: 자연어 요청을 정규화된 작업으로 변환
related:
  - harness:supervisor
  - harness:decision
---

# /harness:intake - Harness Intake

## Overview

사용자의 자연어 요청을 GIDO 작업 유형으로 정규화하고 다음 트랙을 추천한다.

## 출력

- 작업 유형 분류 (feature / bugfix / refactor / ux / review)
- 관련 스펙 식별 (있는 경우)
- 대상 티어 추천 (MVP / Core / Product)
- 다음 트랙 추천
