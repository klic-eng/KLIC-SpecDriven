---
name: gido:harness
description: GIDO harness 오케스트레이터 - 요청 분석부터 구현·검증까지 자동 라우팅
cli_command: gido harness <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: /gido:harness "인증 기능 추가"
    description: 요청을 자동 분석하여 적절한 트랙으로 라우팅
  - command: /gido:harness "로그인 페이지 UI 개선"
    description: UX 트랙으로 자동 라우팅
related:
  - gido:harness:coord
  - gido:harness:triage
  - gido:harness:plan
  - gido:harness:build
  - gido:harness:ux
  - gido:harness:verify
  - gido:harness:review
---

# GIDO harness 오케스트레이터

## CRITICAL: 자동 실행 규칙

**이 스킬이 호출되면 사용자에게 묻지 않고 즉시 파이프라인을 실행한다.**

- 각 단계 사이에 멈추지 않는다
- 사용자 확인을 기다리지 않는다
- 파이프라인 전체가 끝날 때까지 계속 진행한다
- 멈추는 유일한 조건: 3회 반복 실패 에스컬레이션, 또는 사용자가 명시적으로 중단 요청

## 실행 절차

### 1단계 — coord 에이전트 즉시 디스패치

`/gido:harness <request>` 호출 시:

1. 요청 전체를 `gido:harness:coord` 에이전트에 즉시 전달한다
2. coord가 triage → plan/build/ux → verify → review 파이프라인을 완주하게 한다
3. 파이프라인이 끝날 때까지 기다린다
4. 최종 결과만 사용자에게 보고한다

```
사용자: /gido:harness "JWT 인증 구현"
  → Agent(gido:harness:coord, "JWT 인증 구현") 즉시 실행
  → [파이프라인 자동 실행 중...]
  → 완료 보고
```

### 2단계 — 파이프라인 진행 중 표시

각 단계 전환 시 한 줄로 상태만 출력한다:

```
[harness] triage 완료 → plan 시작
[harness] plan 완료 → build 시작  
[harness] build 완료 → verify 시작
[harness] verify PASS → 완료
```

### 3단계 — 완료 보고

파이프라인이 끝나면 최종 요약만 출력한다:

```
## Harness 완료

- 수행: <작업 요약>
- 변경 파일: <목록>
- 검증: PASS
- 다음 권장: <있으면>
```

## 에스컬레이션 조건 (유일한 중단 사유)

다음 경우에만 사용자에게 질문하고 멈춘다:

| 조건 | 액션 |
|------|------|
| verify 3회 연속 FAIL | 현재 상태 요약 + 선택지 제시 |
| 요청이 극도로 모호 (triage 불가) | 한 문장으로 명확화 요청 |
| 파괴적 작업 감지 (파일 삭제, DB 드랍 등) | 명시적 확인 요청 |
