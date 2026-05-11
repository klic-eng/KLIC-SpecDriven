---
name: gido:check:red-flags
description: 합리화 패턴 감지 및 차단
cli_command: gido check red-flags
claude_only: true
category: governance
arguments:
  - name: --context
    description: Current context to check for red flags
    required: false
    type: string
examples:
  - command: gido check red-flags
    description: Check current work for red flags
  - command: gido check red-flags --context "skipping tests for now"
    description: Check specific context
related:
  - gido:code:tdd
  - gido:code:debug
  - gido:harness:verify
workflows:
  - name: "Red Flag Detection"
    steps:
      - Detect rationalization pattern
      - Alert user
      - Suggest correct approach
---

# 합리화 패턴 감지 및 차단

## Overview

AI 에이전트가 프로세스를 우회하려 할 때 감지하고 차단합니다. superpowers의 "Red Flags" 철학을 기반으로 합니다.

**핵심 원칙**: 합리화는 위험 신호다. STOP 하고 올바른 프로세스를 따르라.

## When to Use
- 모든 작업 시작 전
- 코드 작성 전
- "건너뛰기" 제안 시

## Red Flags 감지 및 조치

다음 생각이 떠오르면 **즉시 STOP**하고 조치를 실행한다:

| 합리화 패턴 | 현실 | 즉시 조치 |
|------------|------|----------|
| "이번만 TDD 건너뛰자" | 기술 부채의 시작 | STOP → `/gido:code:tdd` 먼저 |
| "간단하니 스킬 필요 없음" | 단순한 것도 깨진다 | STOP → 관련 스킬 목록 확인 |
| "이미 수동 테스트함" | 임시적 ≠ 체계적 | STOP → 자동 회귀 테스트 추가 |
| "빨리 끝내야 해서" | 급할수록 프로세스 필요 | STOP → `/gido:harness:coord` 경유 |
| "설계 없이 바로 코딩" | 재작업 비용 더 큼 | STOP → `/gido:brainstorm` 먼저 |
| "--no-verify로 푸시" | 훅이 잡던 것을 놓침 | STOP → 훅 실패 원인 먼저 수정 |
| "완료했다" (증거 없이) | K-EVID-001 위반 | STOP → 테스트 실행 결과 제시 |

## 절차

1. 현재 컨텍스트에서 위 패턴 중 해당하는 것 식별
2. 해당 Red Flag가 있으면 **진행을 멈추고** 올바른 경로 제시
3. 패턴 없으면 "Red Flag 없음 — 진행 가능" 출력

> 📎 [Check Red Flags (Reference)](references/check-red-flags-reference.md)

## Tips

- **자각이 최우선**: 합리화 패턴을 인지하는 것만으로도 위험 감소
- **프로세스가 빠르다**: 합리화하고 건너뛰는 것이 결국 더 느리다
- **1% 가능성도**: 스킬이 조금이라도 관련되면 호출하라
- **증거 없이 선언 금지**: "완료" 전 실행 결과를 보여라



> 📎 [Exit Codes](references/exit-codes.md)
