---
name: gido:harness
description: GIDO harness 오케스트레이터 - 요청 분석부터 구현·검증까지 메인 스레드에서 직접 실행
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

## 아키텍처: 메인 스레드 오케스트레이션

coord 에이전트를 거치지 않고 **메인 스레드에서 직접** 파이프라인을 실행한다.
persona(triage/corpus/veritas/ratio/contra/radix/astra/lex/summa)를 1단계 서브에이전트로 직접 디스패치한다.

## 실행 절차

### Phase 0 — 현황 감사 → 모드 분기 (NEW/EXTEND/OPERATE)
### Phase 1 — Triage → `Agent(gido:harness:triage)` 디스패치
### Phase 2 — Plan (필요시) → persona 직접 디스패치:
  - `Agent(contra)` → `{Agent(radix) ‖ Agent(astra) ‖ Agent(lex)}` → `Agent(summa)`
### Phase Gate — tasks.md 선행 완료 확인
### Phase 3 — Build → `Agent(corpus)` 또는 UX → `Agent(harness:ux)` 디스패치
### Phase 3.5 — 논리 검토 → `Agent(ratio)` 디스패치 (강제)
### Phase 4 — Verify → `Agent(veritas)` 디스패치 → PASS/PARTIAL/FAIL 분기
### Phase 5 — Review → `Agent(ratio)` 디스패치 (선택)

```
사용자: /gido:harness "JWT 인증 구현"
  → [Phase 0] 현황 감사
  → [Phase 1] Agent(triage) 디스패치
  → [Phase 3] Agent(corpus) TDD 구현
  → [Phase 3.5] Agent(ratio) 논리 검토
  → [Phase 4] Agent(veritas) 검증
  → [Phase 5] Agent(ratio) 패턴 리뷰
  → 완료 보고
```

### 파이프라인 진행 중 표시

각 단계 전환 시 한 줄로 상태만 출력한다:

```
[harness] Phase 1 완료 → Phase 3
[harness] Phase 3 완료 → Phase 3.5
[harness] Phase 3.5 완료 → Phase 4
[harness] verify PASS → 완료
```

### 완료 보고

파이프라인이 끝나면 최종 요약만 출력한다:

```
## Harness 완료

- 수행: <작업 요약>
- 변경 파일: <목록>
- 검증: PASS
- 다음 권장: <있으면>
```

## 에스컬레이션 조건 (유일한 중단 사유)

| 조건 | 액션 |
|------|------|
| verify 3회 연속 FAIL | 현재 상태 요약 + 선택지 제시 |
| 요청이 극도로 모호 (triage 불가) | 한 문장으로 명확화 요청 |
| 파괴적 작업 감지 (파일 삭제, DB 드랍 등) | 명시적 확인 요청 |
