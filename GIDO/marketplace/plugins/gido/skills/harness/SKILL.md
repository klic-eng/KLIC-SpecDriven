---
name: harness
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

이 스킬은 **메인 대화 스레드에서 직접 실행**된다.
서브에이전트 내부에서 다시 서브에이전트를 디스패치할 수 없으므로(Claude Code 1단계 한계),
**모든 persona 디스패치는 이 메인 스레드에서 수행**한다.

```
이전 (작동 불가 — 3단 트리):
  SKILL → Agent(coord) → Agent(build) → Task(corpus) ✗

현재 (1단계 직접 디스패치):
  SKILL (이 파일 = 메인 스레드)
    ├─ Agent(triage)                               — 분류
    ├─ Agent(contra)                                — 위험 (직렬)
    ├─ {Agent(radix) ‖ Agent(astra) ‖ Agent(lex)}   — 병렬 분석
    ├─ Agent(summa)                                 — 통합
    ├─ Agent(corpus)                                — TDD 구현
    ├─ Agent(ratio)                                 — 논리 검토 (Phase 3.5)
    ├─ Agent(veritas)                               — 검증 (Phase 4)
    └─ Agent(ratio)                                 — 패턴 리뷰 (Phase 5)
```

> coord 에이전트를 거치지 않는다. coord의 절차(Phase 0~5)를 이 스킬이 직접 수행한다.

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
| 스펙 없음, 구현 없음 | **NEW** | → Phase 1 |
| 스펙/구현 일부 존재, 미완료 태스크 있음 | **EXTEND** | → Phase 1 |
| 구현 완료됨, 버그/수정 요청 | **OPERATE** | → Phase Gate → Phase 3 |

```
[Phase 0] 현황 감사 완료
- 모드: NEW | EXTEND | OPERATE
- 기존 구현: <파일 목록 또는 "없음">
- tasks.md: <완료 N개 / 미완료 N개 또는 "없음">
- 진입: <다음 Phase>
```

---

## PHASE 1 — Triage (NEW / EXTEND)

**OPERATE 모드는 이 Phase를 건너뛴다.**

`Agent(subagent_type="gido:harness:triage")`를 디스패치하여 요청을 분류한다.

triage 결과를 받으면 **직접 이해하고 요약한다** (원문 그대로 전달 금지):

```
triage 출력 → 메인 이해 → 라우팅 결정 + 정확한 지시 생성
(파일 경로, 스펙명, 완료 기준 포함)
```

`MUSE Recall`에 `추가 질문 후보` 또는 `trace 위험`이 있으면 spec/interview 또는 spec/edit 질문으로 먼저 환류한다.

```
[harness] Phase 1 완료 → <다음 Phase>
```

---

## PHASE 2 — Plan (아키텍처 변경 시에만)

다음 조건에서만 실행한다:
- 모듈 추가/삭제, 레이어 재구조화
- 새 외부 의존성 도입
- 큰 트레이드오프 판단

그 외에는 건너뛰고 바로 Phase Gate로 간다.

### persona 직접 디스패치

**Step 0: context7** — 외부 의존성 도입 시 필수.
context7 MCP로 공식 docs를 로드한다. 없으면 의존성 판단을 보류한다.

**Step 1: `Agent(contra)` — 직렬, 먼저**

```python
Agent(subagent_type="gido:contra",
      prompt="위험 분석: <주제>\n참조: <context7 docs 있으면>")
```

contra의 리스크 카탈로그를 Step 2~3의 입력으로 사용한다.

**Step 2: 병렬 디스패치 — `{Agent(radix) ‖ Agent(astra) ‖ Agent(lex)}`**

세 에이전트를 **동시에** 디스패치한다 (한 메시지에 3개 Agent 호출):

```python
Agent(subagent_type="gido:radix",  prompt="보수적 분석: <주제>\ncontra 리스크: <목록>")
Agent(subagent_type="gido:astra",  prompt="10X 대안: <주제>\ncontra 리스크: <목록>")
Agent(subagent_type="gido:lex",    prompt="원칙 준수: <주제>\ncontra 리스크: <목록>")
```

**Step 3: `Agent(summa)` — 직렬, 마지막**

```python
Agent(subagent_type="gido:summa",
      prompt="통합 분석:\ncontra: <결과>\nradix: <결과>\nastra: <결과>\nlex: <결과>")
```

### Plan 결과 → build 지시 매핑

summa 결과에서 다음 값을 추출하여 Phase 3 build 지시에 매핑한다:
- `구현 시작점` → build 지시의 `파일 경로`
- `완료 기준` → build 지시의 `완료 기준`
- `Choice (Safe|Balanced|Radical)` → 아키텍처 방향
- `위험 요소의 검증 포인트` → Phase 4 verify 체크리스트

Plan 없이 진행 시: triage 출력의 `spec:라인번호`와 `검증 포인트`를 build 지시에 직접 매핑한다.

```
[harness] Phase 2 완료 → Phase Gate
```

---

## PHASE GATE — Build 전 필수 확인

**이전 Phase가 완료되지 않으면 build를 절대 시작하지 않는다.**

tasks.md가 존재하는 경우 반드시 실행:

```bash
cat .gido/specs/<spec>/tasks.md
```

1. 구현 요청된 작업의 Phase 번호 확인
2. 해당 Phase보다 낮은 모든 Phase의 태스크 상태 확인
3. 미완료(✅ 없음) 태스크가 하나라도 있으면 → **즉시 STOP**

> **예외**: tasks.md가 없으면 Phase Gate skip (출력에 명시)

---

## PHASE 3 — Build / UX (실행)

### Build: `Agent(corpus)` 직접 디스패치

**기능 구현/버그 수정** 시:

```python
Agent(subagent_type="gido:corpus", prompt="""
TDD 구현 지시:
- 구현 대상: <spec 파일:라인 범위>
- 모드: FULL | PARTIAL | OPERATE
- Must-Fix 목록 (PARTIAL/OPERATE 시): <파일:라인>
- 완료 기준: <검증 가능한 기준>
- 반환 형식: Evidence Contract

RED-GREEN-REFACTOR로 구현한다.
spec 밖의 기능을 추가하지 않는다.
최소 diff로 완료한다.
""")
```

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

| 모드 | 조건 | corpus 지시 |
|------|------|-------------|
| **FULL** | Iteration 1, NEW/EXTEND | 전체 태스크 처음부터 |
| **PARTIAL** | Iteration 2+, verify FAIL/PARTIAL | Must-Fix/Should-Fix 파일만 |
| **OPERATE** | OPERATE 진입 | 버그/수정 파일만 |

### UX: `Agent(harness:ux)` 디스패치

**UI/UX 작업** 시:

```python
Agent(subagent_type="gido:harness:ux", prompt="<UX 작업 지시>")
```

ux가 "기술 스택 미정의"로 반환한 경우:
→ Phase 2 (plan)을 실행하여 기술 스택 결정
→ plan 결과를 ux에 전달하여 재디스패치

```
[harness] Phase 3 완료 → Phase 3.5
```

---

## PHASE 3.5 — 논리 검토 (build 직후, verify 전, 강제)

**build Evidence Contract를 받으면 즉시 `Agent(ratio)`를 디스패치한다. 건너뛸 수 없다.**

```python
Agent(subagent_type="gido:ratio", prompt="""
Iterative Review Mode:
- 검토 대상: <build Evidence의 Files Changed 목록>
- 검토 기준:
  1. 스펙 일치 — requirements.md 요구사항 ID ↔ 구현 코드 1:1 대응
  2. 엣지 케이스 — 빈 입력, null, 경계값, 동시 접근 처리
  3. 오류 경로 — 에러 반환/패닉/예외 전파
  4. 상태 불변성 — 함수 실행 전/후 데이터 정합성
- MAX_ROUNDS: 5
- 이슈 발견 시 직접 수정 후 다음 라운드 진행
- 반환: CLEAR TO IMPLEMENT 또는 STUCK
""")
```

| ratio 반환 | 액션 |
|------------|------|
| `CLEAR TO IMPLEMENT` | 즉시 Phase 4 (verify) 진행 |
| `STUCK` | 에스컬레이션 — 해결 못한 이슈 목록 + 선택지 제시 |

```
[Phase 3.5] 논리 검토 완료
- ratio Rounds: N/5
- 발견 이슈: N건 수정 완료
- 결과: CLEAR TO IMPLEMENT → verify 진행
```

---

## PHASE 4 — Verify (항상 실행)

`Agent(veritas)`를 디스패치하여 독립 검증을 수행한다.

```python
Agent(subagent_type="gido:veritas", prompt="""
검증 지시:
- 검사 대상: <build Evidence의 Files Changed 목록>
- 적용 게이트: <Gate Skip Protocol에 따른 목록>
- 판정 기준:
  PASS: Must Fix 없음, Should Fix 3개 이하
  PARTIAL: Must Fix 없음, Should Fix 4개 이상
  FAIL: Must Fix 1개 이상
- 반환 형식: Must Fix / Should Fix + Evidence
""")
```

### Gate Skip Protocol

| 변경 유형 | quality | security | spec | verify |
|-----------|---------|----------|------|--------|
| 코드 변경 | O | O | O | O |
| docs-only | O | SKIP | O | SKIP |
| 스펙 작성/수정 | - | - | O | - |
| 의존성 버전업 | O | O | SKIP | O |

### 판정 분기 (즉시 실행)

```
PASS    → Phase Complete Gate → Phase 5
PARTIAL → Should-Fix 목록 → corpus PARTIAL 재실행 (Iteration +1)
FAIL    → Must-Fix 파일:라인 → corpus PARTIAL 재실행 (Iteration +1)
```

**멈추지 않는다. 판정 즉시 다음 행동을 취한다.**

---

## PHASE COMPLETE GATE — verify PASS 시 필수

tasks.md에서 현재 Phase 태스크를 ✅ 마킹한다:

```bash
sed -i '' 's/- \[ \] /- [x] /g' .gido/specs/<spec>/tasks.md
```

> **⚠️ ✅ 마킹 없이 다음 Phase로 넘어가면 Phase Gate가 영원히 BLOCKED된다.**

---

## PHASE 5 — Review (선택)

코드 변경이 완료된 경우 `Agent(ratio)`로 패턴 축적:

```python
Agent(subagent_type="gido:ratio", prompt="""
패턴 분석:
- 검토 대상: 이번 사이클 변경 파일
- 참조: .gido/muse/memory.md
- 검토 기준: 반복 이슈 패턴 식별, 新패턴 명명
- 반환: 패턴 목록, 권장 muse 업데이트 내용
""")
```

**MUSE 업데이트**: 패턴 발견 시 메인 스레드에서 `.gido/muse/memory.md`를 직접 업데이트한다.
단순 버그 수정은 Phase 5를 생략할 수 있다.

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

## Iteration Protocol (반복 실패)

```
Iteration 1: corpus FULL → veritas → FAIL → Must-Fix 추출
Iteration 2: corpus PARTIAL → veritas → 결과 확인
Iteration 3: corpus PARTIAL → veritas → 결과 확인
3회 모두 FAIL → 에스컬레이션
```

동일 Must-Fix가 2회 연속 반복 → **즉시 에스컬레이션** (접근 방식 문제)

---

## Fallback Protocol

```
build 3회 FAIL → plan으로 후퇴
  → persona 5각도 재분석 → guardrail 재설정
  → plan 결과로 corpus 재시작 (iteration 카운터 리셋)

plan 2회 FAIL → triage로 후퇴
  → 요청 재분류 → 작업 분해 또는 범위 축소 제안

triage 분류 모호 → 사용자 에스컬레이션
```

---

## 에스컬레이션 (유일한 중단 사유)

| 조건 | 액션 |
|------|------|
| verify 3회 연속 FAIL | 상태 + 원인 + 선택지 3가지 제시 |
| 동일 Must-Fix 2회 반복 | 접근 방식 재검토 요청 |
| 파괴적 작업 감지 | 한 문장 확인 요청 |
| triage 분류 불가 | 한 문장 명확화 요청 |
