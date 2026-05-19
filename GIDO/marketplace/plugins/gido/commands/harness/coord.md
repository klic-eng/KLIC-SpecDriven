---
name: gido:harness:coord
description: GIDO harness 조율 - 요청을 triage/plan/build/ux/verify/review로 라우팅
cli_command: gido harness <request>
category: harness
arguments:
  - name: request
    description: 자연어 작업 요청
    required: true
    type: string
examples:
  - command: /gido:harness:coord "인증 기능 추가"
    description: 인증 기능 추가 요청을 자동 라우팅
related:
  - gido:harness:triage
  - gido:harness:plan
  - gido:harness:build
  - gido:harness:ux
  - gido:harness:verify
  - gido:harness:review
---

# GIDO harness coord — 파이프라인 오케스트레이터

## CRITICAL: 연속 실행 원칙

**각 단계 사이에 사용자 입력을 기다리지 않는다. 파이프라인 전체를 중단 없이 실행한다.**

```
WRONG: triage 결과 출력 → 사용자 확인 대기 → ...
RIGHT: 감사 → triage → plan → build → verify → 완료 보고
```

사용자에게 묻는 것은 에스컬레이션 조건에서만 허용된다.

## 전체 루프 구조

```
Phase 0: 현황 감사 → NEW | EXTEND | OPERATE 분기
      │
      ↓ (NEW/EXTEND만)
Phase 1: Triage
      │
      ↓ (아키텍처 변경 시만)
Phase 2: Plan → build 지시 생성 (summa 권장안 기반)
      │
      ↓
Phase Gate ── BLOCKED ──→ STOP: 이전 Phase 미완료 보고
      │ PASS
      ↓
Phase 3: build ←──────────────────────────────────────────────────────┐
  └─ Incremental QA: 태스크 완성 직후 mini-verify (태스크 단위)       │
      │                                                                 │
      ↓                                                                 │
Phase 3.5: 논리 검토 루프 (최대 5회, 강제)                             │
  └─ repo-local context review — 변경 파일 주변 맥락 읽기 + 스펙 대비 논리 확인   │
      │                                                                 │
      ↓                                                                 │
Phase 4: verify (전체 통합 — PASS/PARTIAL/FAIL 판정은 verify.md 기준)  │
      │                                                                 │
   FAIL  → Must-Fix 파일:라인 추출 → Partial Re-run ───────────────────┤ 최대 3회
   PARTIAL→ Should-Fix 목록 추출  → Partial Re-run ────────────────────┘
      │
   PASS
      ↓
Phase Complete Gate → tasks.md ✅ 마킹
      │
Phase 5: review → 완료 선언
```

> **PASS/PARTIAL/FAIL 임계값 정의는 verify.md에 있다. coord는 verify의 판정 결과를 소비할 뿐, 임계값을 독자적으로 판단하지 않는다.**

---

## PHASE 0 — 현황 감사 (항상 가장 먼저)

아무것도 하기 전에 지금 상황을 파악한다.

```bash
git status --short 2>/dev/null | head -20
ls .gido/specs/ 2>/dev/null
find .gido/specs -name "tasks.md" 2>/dev/null | xargs grep -l "" 2>/dev/null
git log --oneline -5 2>/dev/null
```

감사 결과로 실행 모드를 분기한다:

| 상태 | 실행 모드 | 다음 Phase |
|------|-----------|-----------|
| 스펙 없음, 구현 없음 | **NEW** | → Phase 1 (Triage) |
| 스펙/구현 일부 존재, 미완료 태스크 있음 | **EXTEND** | → Phase 1 (Triage, 기존 컨텍스트 포함) |
| 구현 완료됨, 버그/수정 요청 | **OPERATE** | → Phase Gate 경유 후 build (Triage/Plan 생략) |

```
[Phase 0] 현황 감사 완료
- 모드: NEW | EXTEND | OPERATE
- 기존 구현: <파일 목록 또는 "없음">
- tasks.md: <완료 N개 / 미완료 N개 또는 "없음">
- 진입: <다음 Phase>
```

---

## PHASE 1 — Triage (NEW / EXTEND에서 실행)

**OPERATE 모드는 이 Phase를 건너뛴다.**

`gido:harness:triage` 에이전트를 실행한다.

triage 결과를 받으면 **coord가 직접 이해하고 요약한다** (원문 그대로 전달 금지):

```
triage 출력 → coord 이해 → 라우팅 결정 + 정확한 지시 생성
(파일 경로, 스펙명, 완료 기준 포함)
```

`MUSE Recall`에 `추가 질문 후보` 또는 `trace 위험`이 있으면 NEW/EXTEND에서는 spec/interview 또는 spec/edit 질문으로 먼저 환류한다. OPERATE에서는 해당 위험을 build 지시의 검증 포인트에 포함한다.

---

## PHASE 2 — Plan (아키텍처 변경 시에만)

다음 조건에서만 `gido:harness:plan`을 실행한다:
- 모듈 추가/삭제, 레이어 재구조화
- 새 외부 의존성 도입
- 큰 트레이드오프 판단

그 외에는 건너뛰고 바로 Phase Gate로 간다.

**Plan 실행 시 build 지시 생성 방법:**
plan.md의 `### Recommended` 섹션에서 다음 값을 추출하여 Phase 3 build 지시에 매핑한다:
- `구현 시작점` → build 지시의 `파일 경로`
- `완료 기준` → build 지시의 `완료 기준`
- `Choice (Safe|Balanced|Radical)` → build 지시의 아키텍처 방향
- `### 위험 요소`의 `검증 포인트` → Phase 4 verify 지시에 포함

Plan 없이 진행 시: triage 출력의 `spec:라인번호`와 `검증 포인트`를 build 지시에 직접 매핑한다.

---

## PHASE GATE — Build 디스패치 전 필수 확인

**이전 Phase가 완료되지 않으면 build를 절대 시작하지 않는다.**

tasks.md가 존재하는 경우 반드시 실행:

```bash
cat .gido/specs/<spec>/tasks.md
```

1. 구현 요청된 작업의 **Phase 번호** 확인
2. 해당 Phase보다 **낮은 모든 Phase의 태스크** 상태 확인
3. 미완료(✅ 없음) 태스크가 하나라도 있으면 → **즉시 STOP**

```
🚫 Phase Gate BLOCKED

현재 요청: Phase N — <작업명>
미완료 선행 태스크:
  - Phase N-1: <태스크명> (미완료)

Phase N-1을 먼저 완료해야 Phase N 진행 가능.
먼저 진행할 작업: <다음 미완료 태스크>
```

> **예외**: tasks.md가 없으면 Phase Gate skip (출력에 명시)

---

## PHASE 3 — Build / UX (실행)

**기능 구현/버그 수정** → `gido:harness:build` 에이전트 실행

**UI/UX 작업** → `gido:harness:ux` 에이전트 실행

build 지시 형식:
```
- 파일 경로: <정확한 경로>
- 스펙: <스펙명:라인번호>
- 티어: <MVP|Core|Product>
- Phase: <현재 Phase 번호>
- 완료 기준: <테스트 통과 기준>
- Iteration: N/3
- 모드: FULL | PARTIAL | OPERATE
- Must-Fix 대상 (PARTIAL/OPERATE 시): <파일:라인 목록>
```

### 모드별 build 지시

| 모드 | 조건 | build 동작 |
|------|------|-----------|
| **FULL** | Iteration 1, NEW/EXTEND | 전체 태스크 목록 처음부터 구현 |
| **PARTIAL** | Iteration 2+, verify FAIL/PARTIAL | Must-Fix/Should-Fix 파일만 수정 |
| **OPERATE** | OPERATE 모드 진입 | 요청된 버그/수정 파일만 타겟 수정 |

### Partial Re-run (Iteration 2+) — 핵심

verify FAIL 후 재실행 시 **전체 build를 다시 시키지 않는다**.

verify.md 출력의 `### Must Fix` 섹션에서 `file:line` 목록을 추출하여 해당 파일만 수정하도록 지시한다:

```
WRONG: "다시 전체 구현해줘"
RIGHT: "Must-Fix 2건만 수정 (모드: PARTIAL):
  - src/auth.rs:87 — JWT 만료 처리 누락
  - src/auth.rs:142 — 에러 핸들링 패닉 위험
  나머지 파일은 건드리지 않는다."
```

---

## PHASE 3.5 — 논리 검토 (build 직후, verify 전, 강제)

**build Evidence Contract를 받으면 즉시 `Task(ratio)`를 디스패치한다. 건너뛸 수 없다.**

### Task(ratio) 디스패치

build Evidence의 `Files Changed` 목록을 추출하여 ratio에 전달한다:

```
Task(ratio) 디스패치:
  모드: Iterative Review Mode
  검토 대상: <build Evidence의 Files Changed 목록>
  검토 기준:
    1. 스펙 일치 — .gido/specs/<spec>/requirements.md 요구사항 ID ↔ 구현 코드 1:1 대응
    2. 엣지 케이스 — 빈 입력, null, 경계값, 동시 접근 처리 경로 존재 여부
    3. 오류 경로 — 에러 반환/패닉/예외가 호출자까지 전파되는가
    4. 상태 불변성 — 함수 실행 전/후 데이터 정합성 유지 여부
  MAX_ROUNDS: 5
  이슈 발견 시 직접 수정 후 다음 라운드 진행 (유저에게 묻지 않음)
```

ratio는 내부적으로 최대 5 round 루프를 돌며 이슈를 직접 수정하고 `CLEAR TO IMPLEMENT` 또는 `STUCK`을 반환한다.

### coord의 분기

ratio Report의 `### Final State` 섹션의 `- Conclusion:` 라인 값을 읽어 분기한다.

| Task(ratio) 반환 | coord 액션 |
|----------------|-----------|
| `CLEAR TO IMPLEMENT` | 즉시 Phase 4 (verify)로 진행 |
| `STUCK` | 에스컬레이션 — 해결 못한 이슈 목록 + 선택지 제시 |

> ratio는 Iterative Review Mode에서 프로덕션 코드를 직접 수정(Edit)한다. 이것이 Phase 3.5의 의도된 동작이다.

```
[Phase 3.5] 논리 검토 완료
- ratio Rounds: N/5
- 발견 이슈: N건 수정 완료
- 결과: CLEAR TO IMPLEMENT → verify 진행
```

---

## PHASE 4 — Verify (항상 실행)

`gido:harness:verify` 에이전트를 실행한다.

**판정 기준은 verify.md가 정의한다.** coord는 판정 결과(PASS/PARTIAL/FAIL)를 소비하여 아래 분기를 실행한다:

```
PASS    → Phase Complete Gate 실행 → 즉시 review로 진행
PARTIAL → verify.md 출력의 ### Should Fix 목록 추출 → build PARTIAL 지시로 재실행 (Iteration +1)
FAIL    → verify.md 출력의 ### Must Fix 파일:라인 추출 → build PARTIAL 지시로 재실행 (Iteration +1)
```

> verify의 `### Must Fix` / `### Should Fix` 섹션은 veritas 에이전트가 `[MUST]`/`[SHOULD]` 형식으로 출력한 것을 harness-verify가 변환한 값이다.

**멈추지 않는다. 판정 즉시 다음 행동을 취한다.**

---

## PHASE COMPLETE GATE — verify PASS 시 필수

verify PASS 직후 tasks.md에서 현재 Phase 태스크를 ✅ 마킹한다:

```bash
# tasks.md에서 현재 Phase 미완료 태스크를 완료로 업데이트
# [ ] → [x] 패턴 — 대괄호 체크박스 형식 범용 처리
sed -i 's/- \[ \] /- [x] /g' .gido/specs/<spec>/tasks.md
```

마킹 완료 후 선언:
```
✅ Phase N 완료
완료 태스크: Task N.1, Task N.2, ...
다음 허용 Phase: N+1
```

> **⚠️ tasks.md ✅ 마킹 없이 다음 Phase로 넘어가면 Phase Gate가 영원히 BLOCKED된다.**

---

## PHASE 5 — Review (선택)

코드 변경이 완료된 경우 `gido:harness:review`로 패턴 축적.
단순 버그 수정은 생략 가능.

---

## 완료 선언

```
## Harness 완료 (Iteration N/3)

### 수행 작업
- 모드: NEW | EXTEND | OPERATE
- <작업 요약>

### 변경 파일
- path/to/file.rs (+N/-M lines)

### 검증 결과
- cargo test: PASS
- cargo clippy: PASS

### 다음 권장
- <있으면>
```

---

## 반복 실패 처리 (Partial Re-run Protocol)

```
Iteration 1: build FULL → verify → FAIL → Must-Fix 파일:라인 추출
Iteration 2: build PARTIAL (Must-Fix 파일만) → verify → 결과 확인
Iteration 3: build PARTIAL → verify → 결과 확인
3회 모두 FAIL → 에스컬레이션
```

동일 Must-Fix가 2회 연속 반복 → **즉시 에스컬레이션** (코드 문제가 아니라 접근 방식 문제)

---

## 에스컬레이션 (유일한 중단 사유)

| 조건 | 액션 |
|------|------|
| verify 3회 연속 FAIL | 현재 상태 + 원인 요약 + 선택지 3가지 제시 |
| 동일 Must-Fix 2회 반복 | 접근 방식 재검토 요청 |
| 파괴적 작업 감지 | 한 문장 확인 요청 |
| triage 분류 불가 | 한 문장 명확화 요청 |
