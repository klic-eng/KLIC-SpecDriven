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

> 📎 [Reference](references/sponte-strategy-reference.md)
