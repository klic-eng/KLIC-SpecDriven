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
      ↓
Phase 1: Triage (OPERATE면 생략 가능)
      │
      ↓
Phase 2: Plan (아키텍처 변경 시에만)
      │
      ↓
Phase Gate (진입) ── BLOCKED ──→ STOP: 이전 Phase 미완료 보고
      │ PASS
      ↓
Phase 3: build ←─────────────────────────────────────────────┐
  └─ 태스크별 Incremental QA (태스크 완성 즉시 mini-verify)   │
      │                                                        │
      ↓                                                        │
Phase 4: verify (전체 통합)                                   │
      │                                                        │
   FAIL (Must Fix) ──→ [Partial Re-run] 해당 파일만 재수정 ───┘ 최대 3회
   PARTIAL (Should Fix) ──→ Should-Fix 전달 → 재수정 ─────────┘
      │
   PASS
      ↓
Phase Complete Gate → tasks.md ✅ 마킹
      │
Phase 5: review → 완료 선언

3회 FAIL → 에스컬레이션 (tasks.md ✅ 마킹 없음 → Phase 차단 유지)
```

---

## PHASE 0 — 현황 감사 (항상 가장 먼저)

**아무것도 하기 전에 지금 상황을 파악한다.** 이미 절반 구현된 걸 처음부터 다시 짜거나, 완료된 Phase를 다시 밟는 걸 방지한다.

```bash
# 1. 변경 중인 파일 확인
git status --short

# 2. 관련 스펙 존재 여부
ls .gido/specs/ 2>/dev/null

# 3. tasks.md가 있으면 완료 상태 확인
find .gido/specs -name "tasks.md" 2>/dev/null | head -5

# 4. 최근 커밋으로 이미 구현된 내용 파악
git log --oneline -5 2>/dev/null
```

감사 결과로 실행 모드를 분기한다:

| 상태 | 실행 모드 | 설명 |
|------|-----------|------|
| 스펙 없음, 구현 없음 | **NEW** | 전체 파이프라인 실행 |
| 스펙 있음, 일부 구현됨 | **EXTEND** | 기존 컨텍스트 로드 후 미완료 태스크부터 |
| 구현됨, 버그/수정 요청 | **OPERATE** | Triage 간소화, 직접 targeted build |

**NEW** → Phase 1 (Triage) 실행
**EXTEND** → tasks.md 완료 상태 확인 후 Phase Gate → 미완료 태스크 build
**OPERATE** → Triage 없이 직접 Phase Gate → targeted build

감사 결과 출력:
```
[Phase 0] 현황 감사 완료
- 모드: NEW | EXTEND | OPERATE
- 기존 구현: <있으면 파일 목록, 없으면 "없음">
- tasks.md: <있으면 완료/미완료 개수>
- 다음: <어떤 Phase로 진입하는지>
```

---

## PHASE 1 — Triage (NEW/EXTEND에서 실행)

`gido:harness:triage` 에이전트를 실행한다.

OPERATE 모드에서는 생략하고 직접 Phase Gate → build.

triage 결과를 받으면 **coord가 직접 이해하고 요약한다** (원문 그대로 전달 금지):

```
triage 출력 → coord 이해 → 라우팅 결정 + 정확한 지시 생성
(파일 경로, 스펙명, 완료 기준 포함)
```

---

## PHASE 2 — Plan (아키텍처 변경 시)

다음 조건에서만 `gido:harness:plan`을 실행한다:
- 모듈 추가/삭제, 레이어 재구조화
- 새 외부 의존성 도입
- 큰 트레이드오프 판단

그 외에는 건너뛰고 바로 Phase Gate로 간다.

plan 완료 후 → **즉시 Phase Gate로 진행**

---

## PHASE GATE — Build 디스패치 전 필수 확인

**이전 Phase가 완료되지 않으면 build를 절대 시작하지 않는다.**

tasks.md가 존재하는 경우 반드시 실행:

```bash
cat .gido/specs/<spec>/tasks.md
```

확인 절차:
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

모든 선행 Phase ✅ 확인된 경우에만 build로 진행.

> **예외**: tasks.md가 없으면 Phase Gate를 skip하고 build 진행 (단, 출력에 "tasks.md 없음 - Phase Gate skip" 명시)

---

## PHASE 3 — Build / UX (실행)

**기능 구현/버그 수정** → `gido:harness:build` 에이전트 실행

**UI/UX 작업** → `gido:harness:ux` 에이전트 실행 (plan과 병렬 가능)

build 에이전트에게 전달하는 지시:
```
- 파일 경로: <정확한 경로>
- 스펙: <스펙명:라인번호>
- 티어: <MVP|Core|Product>
- Phase: <현재 Phase 번호>
- 완료 기준: <테스트 통과 기준>
- Iteration: 1/3
- 모드: FULL | PARTIAL (Iteration 2+는 PARTIAL)
- Must-Fix 대상 (PARTIAL 시): <파일:라인 목록>
```

### Iteration 2+ — Partial Re-run (핵심)

verify FAIL 후 재실행 시 **전체 build를 다시 시키지 않는다**.

Must-Fix 목록에서 파일:라인을 추출하여 해당 파일만 수정하도록 지시한다:

```
WRONG: "다시 전체 구현해줘"
RIGHT: "Must-Fix 2건만 수정:
  - GIDO/src/auth.rs:87 — JWT 만료 처리 누락
  - GIDO/src/auth.rs:142 — 에러 핸들링 패닉 위험
  나머지 파일은 건드리지 않는다."
```

이미 PASS한 태스크는 재실행하지 않는다.

build/ux 완료 후 → **즉시 verify로 진행**

---

## PHASE 4 — Verify (항상 실행)

`gido:harness:verify` 에이전트를 실행한다.

결과에 따라 즉시 분기:

```
PASS    → Phase Complete Gate 실행 → 즉시 review로 진행
PARTIAL → Should-Fix를 build에 전달 (PARTIAL Re-run) → 재실행 (Iteration 2)
FAIL    → Must-Fix 파일:라인 목록 추출 → build에 PARTIAL 지시 → 재실행 (Iteration 2)
```

**verify 결과를 보고하고 멈추지 않는다. 결과에 따라 즉시 다음 행동을 취한다.**

---

## PHASE COMPLETE GATE — verify PASS 시 필수

verify PASS 판정 직후 반드시 실행:

1. **tasks.md에서 현재 Phase 태스크 ✅ 표시**:
   ```bash
   # tasks.md의 현재 Phase 태스크들을 ✅로 업데이트
   # [ ] Task X.Y: <태스크명> → [x] Task X.Y: <태스크명>
   ```

2. **Phase Complete 선언** (출력 필수):
   ```
   ✅ Phase N 완료

   완료 태스크:
     - Task N.1: <태스크명>
     - Task N.2: <태스크명>

   다음 허용 Phase: N+1
   ```

3. **verify PARTIAL인 경우**: Should-Fix 반영 → 재빌드 → 재검증 → PASS 후에만 ✅ 마킹

> **⚠️ tasks.md ✅ 마킹 없이 다음 Phase로 넘어가면 Phase Gate가 영원히 BLOCKED된다.**
> verify PASS = Phase Complete = tasks.md ✅ 이 세 가지는 동시에 일어난다.

---

## PHASE 5 — Review (선택)

코드 변경이 완료된 경우 `gido:harness:review`로 패턴 축적.
단순 버그 수정은 생략 가능.

---

## 완료 선언

모든 단계가 끝나면 사용자에게 최종 보고:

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
Iteration 1: build FULL 실행 → verify FAIL → Must-Fix 파일:라인 추출
Iteration 2: build PARTIAL (Must-Fix 파일만) → verify 재실행
Iteration 3: build PARTIAL → verify 재실행
3회 모두 FAIL → 에스컬레이션
```

**Partial Re-run 규칙**:
- Must-Fix 파일 외 수정 금지
- 이미 PASS한 테스트는 재실행하지 않음
- 동일 Must-Fix가 2회 연속 반복 → 즉시 에스컬레이션 (접근 방식 문제)

---

## 에스컬레이션 (유일한 중단 사유)

| 조건 | 액션 |
|------|------|
| verify 3회 연속 FAIL | 현재 상태 + 원인 요약 + 선택지 3가지 제시 |
| 동일 Must-Fix 2회 반복 | 접근 방식 재검토 요청 |
| 파괴적 작업 감지 | 한 문장 확인 요청 |
| triage 분류 불가 | 한 문장 명확화 요청 |

에스컬레이션 외에는 사용자에게 묻지 않는다.
