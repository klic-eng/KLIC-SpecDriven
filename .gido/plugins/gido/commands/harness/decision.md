---
name: gido:harness:decision
description: GIDO harness 의사결정 - contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리
cli_command: gido harness decision <topic>
category: harness
arguments:
  - name: topic
    description: 설계 결정이 필요한 주제
    required: true
    type: string
examples:
  - command: gido harness decision "인증 방식 선택"
    description: 다각도 분석으로 설계 선택지 정리
related:
  - harness:supervisor
  - harness:delivery
---

# /harness:decision - Harness Decision

## Overview

contra/radix/astra/lex/summa 패턴으로 설계 선택지를 분석하고 권장안을 도출한다.

## 분석 패턴

| 패턴 | 역할 |
|------|------|
| contra | 악마의 변호인 - 위험/반대 의견 제시 |
| radix | 제1원리 탐구 - 근본 원인 분석 |
| astra | 비전가 - 10X 도약 가능성 탐색 |
| lex | 원칙 수호자 - 규칙/제약 준수 확인 |
| summa | 변증법적 통합자 - 최종 결론 도출 |
