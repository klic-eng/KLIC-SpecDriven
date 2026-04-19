---
name: gido:code:trailer
description: Generate structured git trailers for commit metadata (K-EVIDENCE aligned)
cli_command: gido code trailer [options]
category: code
arguments:
  - name: --constraint
    description: Technical constraints that shaped the solution
    required: false
    type: string
  - name: --rejected
    description: Approaches considered and rejected (with reason)
    required: false
    type: string
  - name: --directive
    description: Intentional deviations from best practices (with justification)
    required: false
    type: string
  - name: --confidence
    description: Confidence level: high | medium | low
    required: false
    type: string
  - name: --scope-risk
    description: Blast radius: narrow | medium | wide
    required: false
    type: string
  - name: --not-tested
    description: What was NOT tested (transparency)
    required: false
    type: string
examples:
  - command: gido code trailer
    description: Interactive trailer generation
  - command: gido code trailer --confidence high --scope-risk narrow
    description: Quick trailer with key fields
related:
  - gido:code:ship
  - gido:code:review
  - gido:check:gate
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:code:trailer
      - gido:code:ship
---

# /gido:code:trailer - Git Trailer Generator

## Overview

커밋 메시지에 구조화된 git 트레일러를 생성한다. 트레일러는 제약, 의사결정, 리스크에 대한 투명한 메타데이터를 제공한다.

**MANUAL TRIGGER ONLY**: 커밋 전에 실행한다.

## Trailer Format

Git trailer 형식 (RFC-compliant):

```
Constraint: <솔루션을 형성한 기술적 제약>
Rejected: <검토 후 기각된 접근법과 사유>
Directive: <의도적 베스트 프랙티스 이탈> (정당화)
Confidence: <high|medium|low>
Scope-risk: <narrow|medium|wide>
Not-tested: <테스트되지 않은 항목>
```

## K-EVIDENCE 정렬

| Trailer | K-EVID Rule | 목적 |
|---------|-------------|------|
| Constraint | K-EVID-001 | 솔루션을 제한한 증거 명시 |
| Rejected | K-EVID-005 | 대안의 반증 조건 기록 |
| Directive | K-EVID-004 | 진행/보류 결정의 근거 제공 |
| Confidence | K-EVID-006 | 확신 수준이 증거 강도를 초과하지 않음 |
| Scope-risk | K-EVID-007 | 변경 범위에 대한 사실 명시 |
| Not-tested | K-EVID-002 | "작동한다" 대신 실제 테스트 항목 명시 |

## Interactive Mode

인자 없이 실행 시 각 트레일러 필드를 순차적으로 질문:

1. 솔루션을 제한한 기술적 제약이 있는가?
2. 검토 후 기각된 접근법이 있는가?
3. 의도적으로 베스트 프랙티스에서 벗어난 부분이 있는가?
4. Confidence 레벨 (기본값: medium)
5. 변경 범위 (기본값: narrow)
6. 테스트되지 않은 항목이 있는가?

## Quick Mode

필드를 직접 지정하면 나머지만 대화형으로 수집:

```bash
gido code trailer --confidence high --scope-risk narrow --not-tested "concurrent refresh from multiple devices"
```

## Output

커밋 메시지 본문에 추가할 트레일러 문자열을 출력:

```
feat(auth): add JWT token refresh

Implements token refresh per G-SFR-AUTH-003.

Constraint: Must use RS256 algorithm (existing key infrastructure)
Rejected: Session-based refresh (incompatible with stateless architecture)
Directive: Short expiry (5min) instead of 15min (security hardening, K-SEC-001)
Confidence: high
Scope-risk: narrow
Not-tested: Refresh under concurrent requests from multiple devices
```

## Ship Pipeline 통합

`/gido:code:ship` 파이프라인의 Step 9.5에서 자동 실행.
`/gido:code:review` 결과에서 Confidence/Scope-risk를 자동 계산.
