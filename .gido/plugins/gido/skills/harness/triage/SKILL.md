---
name: harness:triage
description: GIDO harness 분류 - 사용자 요청을 작업 유형으로 분류
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: /gido:harness:triage "인증 기능 추가해줘"
    description: 자연어 요청을 분류된 작업으로 변환
related:
  - gido:harness  # 오케스트레이터 (coord 역할 흡수)
  - gido:harness:plan
---

# GIDO harness 분류

## 역할

메인 스레드 파이프라인의 Phase 1 단계. 요청을 분류하기 전에 **현재 구현 상태를 먼저 파악**한다.
분류 완료 후 구조화된 결과를 즉시 반환하고 종료한다.
다음 단계(plan/build/ux) 결정은 메인 스레드가 한다. triage가 직접 다음 단계를 실행하지 않는다.

## 실행 규칙

각 단계 사이에 멈추지 않는다. 현황 파악 → 분류 → 출력 순서대로 중단 없이 진행한다.

---

## 0단계 — 현황 파악 (분류 전 필수)

요청을 분류하기 전에 지금 상태를 확인한다.

```bash
# 1. 관련 스펙 존재 여부
ls .gido/specs/ 2>/dev/null | grep -i "<요청 키워드>"

# 2. 변경 중인 파일 (이미 작업 중인 게 있는지)
git status --short 2>/dev/null | head -20

# 3. tasks.md가 있으면 완료 상태 확인
find .gido/specs -name "tasks.md" 2>/dev/null -exec echo "=== {} ===" \; -exec cat {} \; 2>/dev/null | head -40

# 4. muse memory에서 관련 반복 이슈 확인
grep -i "<요청 키워드>" .gido/muse/memory.md 2>/dev/null | head -5
```

현황 파악 결과로 실행 상태를 분류한다:

| 상태 | 설명 | 처리 |
|------|------|------|
| **NEW** | 스펙 없음, 구현 없음 | 1단계 진행 |
| **EXTEND** | 스펙/구현 일부 존재, 미완료 태스크 있음 | 1단계 진행 |
| **OPERATE** | 구현 완료됨, 버그/수정/리팩터 요청 | **즉시 반환** — 1단계 생략, 메인 스레드가 Phase Gate로 직접 진입 |

> OPERATE 감지 시 1단계(요청 분류)를 건너뛰고 `state: OPERATE`만 반환한다.

---

## 1단계 — 요청 분류

추가 질문 없이 즉시 분류한다. 모호한 요청도 최선의 추론으로 분류하고 confidence를 낮게 표시한다.

분류 유형:
- `spec` — 요구사항 정의/정리/보강
- `feature` — 새 기능 구현
- `bugfix` — 결함 수정
- `refactor` — 구조 개선 (동작 유지)
- `ux` — FDE/프로토타입/UI 구조
- `review` — 코드/설계/결과 리뷰
- `experiment` — sponte/실험 루프
- `governance` — 헌법/규칙/준수 판단

> **OPERATE 모드(Phase 0 판정 결과)는 triage를 거치지 않는다.** 메인 스레드가 Phase Gate로 직접 진입한다.

---

## 출력 형식 (반드시 이 구조로)

```
## Triage Result

### 현황 파악
- state: NEW | EXTEND | OPERATE
- 기존 스펙: <경로 또는 "없음">
- 기존 구현: <파일 목록 또는 "없음">
- tasks.md: <완료 N개 / 미완료 N개 또는 "없음">
- 반복 이슈: <memory.md 히트 내용 또는 "없음">

### MUSE Recall
- 관련 반복 이슈: <memory.md 히트 내용 또는 "없음">
- 추가 질문 후보: <과거 학습으로 인해 spec/interview에 물어야 할 질문 또는 "없음">
- trace 위험: <Decision→Requirement→Acceptance→Task 중 끊길 가능성이 있는 지점 또는 "없음">

### 분류
- type: feature | bugfix | refactor | ux | review | spec
- spec: <스펙명 또는 null>
- tier: MVP | Core | Product | unknown
- track: plan→build | ux→verify | verify | review
- confidence: high | medium | low
- summary: <한 문장 요약>
- preconditions: <선행 확인 필요 항목, 없으면 none>

### 메인 스레드 권장 진입점
- EXTEND/OPERATE: Phase Gate 직접 진입 가능 여부: yes | no
- 이유: <왜 해당 모드가 적절한지>
```

메인 스레드는 이 출력을 읽고 이해한 뒤 다음 트랙을 결정한다.
