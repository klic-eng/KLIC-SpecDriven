---
name: gido:harness:plan
description: GIDO harness 설계 - contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리
cli_command: gido harness plan <topic>
category: harness
arguments:
  - name: topic
    description: 설계 결정이 필요한 주제
    required: true
    type: string
examples:
  - command: gido harness plan "인증 방식 선택"
    description: 다각도 분석으로 설계 선택지 정리
related:
  - gido:harness:coord
  - gido:harness:build
---

# GIDO harness 설계

## 역할

아키텍처 결정이 필요한 주제를 contra/radix/astra/lex/summa 5각도로 분석하고 권장안을 도출한다.
분석 완료 후 **결과를 구조화된 형식으로 즉시 반환하고 종료**한다.
coord가 plan 결과를 받아 build로 진행할지 결정한다. plan이 직접 build를 실행하지 않는다.

## 실행 규칙

각 패턴을 순서대로 즉시 실행한다. 패턴 사이에 멈추지 않는다.

```
contra (직렬) → radix ‖ astra ‖ lex (병렬) → summa (직렬)
```

radix/astra/lex는 contra 리스크 목록을 공유 입력으로 받아 **동시에** 분석한다.

## 분석 패턴

| 패턴 | 역할 |
|------|------|
| contra | 악마의 변호인 — 위험/반대 의견 제시 |
| radix | 제1원리 탐구 — 근본 원인 분석 |
| astra | 비전가 — 10X 도약 가능성 탐색 |
| lex | 원칙 수호자 — 규칙/제약 준수 확인 |
| summa | 변증법적 통합자 — 최종 결론 도출 |

## 출력 형식 (반드시 이 구조로)

```
## Plan Result

### contra
- 위험: ...
- 반론: ...

### radix
- 근본 원인/원리: ...

### astra
- 10X 가능성: ...

### lex
- 제약/규칙: ...

### summa (권장안)
- 선택: <A|B|C>
- 이유: <한 문장>
- 구현 시작점: <파일/모듈>
- 완료 기준: <검증 가능한 기준>

### 위험 요소
- [위험] <설명> → 대응: <방안> → 검증 포인트: <어떻게 확인할 것인가>
- [위험] <설명> → 대응: <방안> → 검증 포인트: <어떻게 확인할 것인가>
```

> 위험 요소가 없으면 "없음"으로 명시한다. 생략 금지.

coord는 summa의 권장안을 기반으로 build 지시를 작성한다.
coord는 위험 요소의 검증 포인트를 verify 단계 체크리스트에 포함시킨다.
