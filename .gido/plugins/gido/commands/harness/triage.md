---
name: gido:harness:triage
description: GIDO harness 분류 - 사용자 요청을 작업 유형으로 분류
cli_command: gido harness triage <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: gido harness triage "인증 기능 추가해줘"
    description: 자연어 요청을 분류된 작업으로 변환
related:
  - gido:harness:coord
  - gido:harness:plan
---

# GIDO harness 분류

## 역할

coord 파이프라인의 첫 번째 단계. 요청을 분류한 뒤 **구조화된 결과를 즉시 반환하고 종료**한다.
다음 단계(plan/build/ux) 결정은 coord가 한다. triage가 직접 다음 단계를 실행하지 않는다.

## 실행 규칙

- 추가 질문 없이 즉시 분류한다
- 모호한 요청도 최선의 추론으로 분류하고 confidence를 낮게 표시한다
- 분류 완료 즉시 아래 형식으로 출력하고 종료한다

## 출력 형식 (반드시 이 구조로)

```
## Triage Result

- type: feature | bugfix | refactor | ux | review
- spec: <스펙명 또는 null>
- tier: MVP | Core | Product | unknown
- track: plan→build | ux→verify | verify | review
- confidence: high | medium | low
- summary: <한 문장 요약>
- preconditions: <선행 확인 필요 항목, 없으면 none>
```

coord는 이 출력을 읽고 이해한 뒤 다음 트랙을 결정한다.
