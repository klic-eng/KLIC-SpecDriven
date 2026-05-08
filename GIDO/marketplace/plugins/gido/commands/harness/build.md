---
name: gido:harness:build
description: GIDO harness 구현 - corpus/tdd-implementer 패턴으로 테스트 우선 구현
cli_command: gido harness build <spec>
category: harness
arguments:
  - name: spec
    description: 구현할 스펙명 또는 작업 설명
    required: true
    type: string
examples:
  - command: gido harness build "user-auth"
    description: user-auth 스펙 기반 TDD 구현
related:
  - gido:harness:coord
  - gido:harness:plan
  - gido:harness:verify
---

# GIDO harness 구현 - corpus/tdd-implementer 패턴으로 테스트 우선 구현

## Overview

corpus/tdd-implementer 패턴으로 테스트 우선 구현을 수행한다.

## 워크플로우

1. 스펙 파싱 → 요구사항 추출
2. 실패하는 테스트 먼저 작성 (RED)
3. 최소 구현으로 테스트 통과 (GREEN)
4. 리팩토링 (REFACTOR)
5. lint + clippy 통과 확인
