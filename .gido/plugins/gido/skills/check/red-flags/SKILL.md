---
name: gido:check:red-flags
description: 합리화 패턴 감지 및 차단
cli_command: gido red-flags
category: governance
arguments:
  - name: --context
    description: Current context to check for red flags
    required: false
    type: string
examples:
  - command: gido red-flags
    description: Check current work for red flags
  - command: gido red-flags --context "skipping tests for now"
    description: Check specific context
related:
  - gido:tdd
  - gido:debug
  - gido:verify
workflows:
  - name: "Red Flag Detection"
    steps:
      - Detect rationalization pattern
      - Alert user
      - Suggest correct approach
---

# /gido:red-flags - 합리화 패턴 감지

## Overview

AI 에이전트가 프로세스를 우회하려 할 때 감지하고 차단합니다. superpowers의 "Red Flags" 철학을 기반으로 합니다.

**핵심 원칙**: 합리화는 위험 신호다. STOP 하고 올바른 프로세스를 따르라.

## When to Use
- 모든 작업 시작 전
- 코드 작성 전
- "건너뛰기" 제안 시

> 📎 [Reference](references/check-red-flags-reference.md)

## Integration with Quality Gate

> 📎 [Reference](references/check-red-flags-reference.md)

## Tips

- **자각이 최우선**: 합리화 패턴을 인지하는 것만으로도 위험 감소
- **프로세스가 빠르다**: 합리화하고 건너뛰는 것이 결국 더 느리다
- **1% 가능성도**: 스킬이 조금이라도 관련되면 호출하라
- **증거 없이 선언 금지**: "완료" 전 실행 결과를 보여라

