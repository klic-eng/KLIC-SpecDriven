---
name: brainstorm
description: 브레인스토밍 + 심층질의
arguments:
  - name: topic
    description: 브레인스토밍 주제 (예: "사용자 인증 시스템")
    required: false
  - name: --alternatives
    description: 대안 개수 (기본 3)
    required: false
  - name: --with-diagrams
    description: 아키텍처 다이어그램 포함
    required: false
  - name: --quick
    description: 심층질의 생략, 대안 생성만
    required: false
---

# /gido:brainstorm - 브레인스토밍

아이디어 탐색, 대안 생성, 심층질의를 통한 설계 확정을 수행한다.

## Steps

### 1. 탐색 (Explore)

코드베이스를 탐색하여 기존 패턴과 제약을 파악한다.

- `.gido/artifacts/` 스캔 — `consult_when`이 현재 주제와 관련된 아티팩트 로드
- `.gido/artifacts/glossary.md` 로드 — 기존 용어사전 확인
- `docs/adr/` 확인 — 기존 아키텍처 결정 파악
- 관련 스펙(`.gido/specs/`) 탐색 — 중복/충돌 여부 확인
- 코드에서 답을 찾을 수 있으면 코드를 먼저 탐색

### 2. 생성 (Generate)

3개 이상의 대안 접근법을 생성하고 각각의 트레이드오프를 분석한다.

- 평가 기준: 확장성, 보안, 복잡도, 스펙 준수성
- 각 대안의 장단점을 명시적으로 나열
- 사용자에게 대안 선택을 요청

### 3. 심층질의 (Deep-Probe)

선택된 대안에 대해 한 번에 하나씩 심층 질문을 수행한다. `--quick` 시 생략.

**질문 규칙**:
- 한 번에 하나의 질문만, 사용자 피드백 대기
- 코드에서 답을 찾을 수 있으면 코드를 먼저 탐색
- 용어 충돌 감지: "용어사전에 'X'가 Y로 정의되어 있는데, 지금은 Z처럼 사용 중 — 어느 쪽인가?"
- 애매한 용어: "지금 '계정'이라고 했는데, 고객(Customer)인가 사용자(User)인가?"
- 구체적 시나리오로 엣지 케이스 압박
- 코드와 모순 시 즉시 표면화: "코드는 전체 주문을 취소하는데, 방금 부분 취소 가능하다고 했다 — 어느 쪽인가?"

### 4. 결정 (Decide)

심층질의 결과를 바탕으로 최종 접근법을 확정한다.

- 선택 근거를 명시적으로 기록
- 제외된 대안과 제외 사유를 간략히 정리

### 5. 기록 (Document)

결정된 내용을 즉시 기록한다.

- `.gido/artifacts/glossary.md` 인라인 업데이트 — 새로 확정된 용어 추가 (배치 금지)
- ADR 생성 — 3조건 모두 충족 시에만:
  1. 되돌리기 어려움
  2. 놀라움 (미래 독자가 의문을 가질 결정)
  3. 실제 트레이드오프 (genuine한 대안이 있었음)

### 6. 다음 (Next)

`/gido:spec new`로 확정된 접근법을 정식 스펙으로 변환할 것을 권장한다.

> 📎 [심층질의 참고](references/deep-probe-reference.md)
> 📎 [용어사전 형식](references/glossary-format-reference.md)
