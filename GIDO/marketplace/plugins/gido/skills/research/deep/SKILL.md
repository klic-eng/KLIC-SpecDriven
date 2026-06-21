---
name: gido:research:deep
description: DuMate 다중에이전트 재귀 딥리서치 - Stanford STORM 다관점 출처 grounding + DuMate 재귀 검색/루브릭 추론을 harness 정렬 파이프라인으로 구현. 메인 스레드가 triage→plan→search→verify→review를 직접 오케스트레이션. philosophical 에이전트(contra/radix/astra/lex/summa/ratio/veritas) 재사용, 병렬 Search Agent(general-purpose)가 각자 내부 WebSearch 루프, Copula 지식그래프+MUSE 메모리 축적. 트리거 — "딥리서치", "다관점 조사", "재귀 리서치", "DuMate 방식", "출처 강제 조사", "/gido:research:deep".
category: research
arguments:
  - name: topic
    description: 연구 주제 (자연어)
    required: true
    type: string
examples:
  - command: /gido:research:deep "바이브코딩 수익화 현실"
    description: 다관점 재귀 딥리서치 → 출처강제 report.md
related:
  - gido:harness
  - gido:copula
  - gido:muse
---

# gido:research:deep — DuMate 재귀 딥리서치 오케스트레이터

> **메인 스레드 = Agent Core.** Phase 0-5를 직접 실행한다. 모든 에이전트 디스패치는 이 메인 스레드에서(1-level 제약). cmux·Python·외부CLI 의존 없음.
>
> 방법론: Stanford STORM(다관점 질문 + 출처 grounding, arXiv 2402.14207) + DuMate-DeepResearch(재귀 검색 + 루브릭 추론, 2026). harness 구조 재사용.
>
> 설계 원본: `docs/superpowers/specs/2026-06-21-research-deep-design.md`

## CRITICAL: 자동 실행 규칙

**이 스킬이 호출되면 에스컬레이션 조건에서만 멈추고, 그 외에는 파이프라인 전체를 중단 없이 실행한다.** (harness SKILL.md 규칙 계승)

멈추는 유일한 조건: verify 3회 연속 FAIL, 동일 Must-Fix 2회 반복, 파괴적 판단, 주제 불명확(1회만 명확화 질문).

## 아키텍처: 메인 스레드 오케스트레이션 (1-level)

서브에이전트 내부에서 다시 서브에이전트 디스패치 불가(Claude Code 1단계 한계). **모든 에이전트 디스패치는 이 메인 스레드에서.** Search Agent는 general-purpose 서브에이전트가 **스스로** WebSearch/WebFetch 툴루프(중첩 디스패치 아님).

```
SKILL (메인 스레드 = Agent Core)
  ├─ gido copula search            — 선행 지식 회수 (Phase 0)
  ├─ 메인 인라인 triage             — 연구유형/범위 (Phase 1, harness:triage 비재사용)
  ├─ Agent(contra)                 — 위험/편향 (Phase 2, 직렬)
  ├─ {Agent(radix)‖Agent(astra)‖Agent(lex)}  — 본질/10X/원칙 (Phase 2, 병렬)
  ├─ Agent(summa)                  — 로드맵+루브릭 통합 (Phase 2, 직렬)
  ├─ {Agent(general-purpose)×N}    — Search Agent, 각자 내부 WebSearch루프 (Phase 3, 병렬)
  ├─ Agent(ratio)                  — 논리검토 (Phase 3.5, 강제)
  ├─ Agent(veritas)                — 검토+루브릭채점 (Phase 4)
  ├─ Agent(summa)                  — 종합 (Phase 5)
  ├─ Agent(ratio)                  — 패턴리뷰 (Phase 5)
  ├─ gido copula index             — 지식그래프 색인 (Phase 5)
  └─ Write .gido/muse/memory.md    — 패턴축적 (Phase 5, 직접 Write)
```

## DuMate 3 메커니즘 ↔ Phase 매핑

| DuMate 메커니즘 | 구현 위치 |
|---|---|
| 그래프 동적계획 (reflection/re-plan/backtrack/병렬분기) | Phase 2 roadmap + Iteration Protocol |
| 재귀 이중수준 (내부 Search Agent 자기루프) | Phase 3 general-purpose 내부 WebSearch 루프 |
| 루브릭 test-time 최적화 (adaptive stop) | Phase 2 rubric + Phase 4 veritas PASS/PARTIAL/FAIL |

---

## PHASE 0 — 감사 + 셋업

```bash
git status --short 2>/dev/null | head -10
ls .gido/research/ 2>/dev/null          # 기존 run 확인 → NEW/EXTEND/RESUME
gido copula search "<topic>" 2>/dev/null # 선행 지식 회수 (Planner 입력)
```

- 기존 `<slug>/` 있으면 EXTEND/RESUME, 없으면 NEW.
- `.gido/muse/memory.md` Read → 학습된 리서치 패턴 참조.
- 주제 모호시 **1회만** 재질문(범위·기간·지역·관심각도). slug 결정(kebab, 한글은 음차 또는 사용자 확인).
- `RUN_DIR=.gido/research/<slug>/`; `mkdir -p "$RUN_DIR/agents"`.
- **topic-type 감지** (Phase 3 라우팅 기준): 주제가 repo 내 파일/모듈/구조를 지칭하면 `internal`, 외부 세계(논문/시사/제품/트렌드)면 `external`, 혼합이면 `mixed`. **자동분류 후 사용자에게 1회 확인** (오분류 비용 제거 — K-KAR-001). 결과를 `RUN_DIR/topic-type` 에 기록.
- **repo SHA pinning** (`internal`/`mixed` 시): `git rev-parse HEAD > RUN_DIR/repo-sha`. path:line 출처는 이 SHA에서만 검증 가능하므로 필수 (DuMate 출처검증 정합).

> 게이트: 주제 1줄 + 모드 + RUN_DIR + topic-type 확정 시 Phase 1.

## PHASE 1 — Triage (메인 인라인)

**메인 스레드가 직접 분류.** `harness:triage`는 spec/feature/ux 트랙만 분류하므로 재사용 불가.

연구유형 4종 판정:
- **탐색**(개관) — 주제 전반 지도
- **비교** — 둘 이상 대안 대조
- **심층**(단일 심층) — 한 좁은 질문 파고들기
- **모순해명** — 갈등/논쟁 구조 분석

범위·기간·지역·관심각도 확정. 완료기준(루브릭 시드: coverage/필수 출처유형/깊이/모순허용역치) 정의 → Phase 2 입력.

## PHASE 2 — Plan (로드맵 + 루브릭, harness:plan 패턴)

### Step 1: `Agent(contra)` 직렬 — 위험/편향 카탈로그

```python
Agent(subagent_type="gido:contra",
      prompt="리서치 위험/편향 분석: <topic>\n범위: <Phase 1 결과>\n출처 편향·모순소지·사각지대 후보 도출")
```

### Step 2: 병렬 — `{Agent(radix) ‖ Agent(astra) ‖ Agent(lex)}` (한 메시지 3호출)

```python
Agent(subagent_type="gido:radix", prompt="제1원리 분해: <topic>\ncontra 위험: <목록>\n핵심 하위질문 + 본질 추출")
Agent(subagent_type="gido:astra", prompt="10X 관점: <topic>\ncontra 위험: <목록>\n비주류/미래 신호 하위질문")
Agent(subagent_type="gido:lex",   prompt="원칙/기준: <topic>\ncontra 위험: <목록>\n루브릭 품질기준(coverage/출처유형/깊이/모순허용) 초안")
```

### Step 3: `Agent(summa)` 직렬 — 통합

```python
Agent(subagent_type="gido:summa",
      prompt="리서치 로드맵+루브릭 통합:\ncontra: <결과>\nradix: <결과>\nastra: <결과>\nlex: <결과>\n산출: (1) 하위질문 graph[ID·의존성·관점배정], (2) 루브릭[coverage/출처유형/깊이/모순허용]")
```

산출 파일:
- `roadmap.md` — 하위질문 graph (breadth ≤ 6, 관점/질문 ≤ 4). `= tasks` (Phase Gate용).
- `rubric.md` — 품질 루브릭 (Phase 4 채점 기준).

```
[research:deep] Phase 2 완료 → Phase Gate
```

## PHASE GATE

`roadmap.md` 하위질문 의존성 확인. 선행 미완료 시 STOP (harness Phase Gate 동일).

## PHASE 3 — Search (병렬, DuMate 내부루프, topic-type 라우팅)

roadmap 각 (하위질문 × 배정 관점) → `Agent(general-purpose)` **병렬** 디스패치. **툴루프 종류는 Phase 0 topic-type 에 따라 분기** — internal 주제엔 Grep+Read 가 WebSearch 보다 우월 (dogfood 검증), external 은 현행 WebSearch.

```python
# topic-type 에 따른 툴루프/출처형식 분기
TOOLLOOP = {
  "internal": "Grep+Read 툴루프 → 출처 [출처:path:line] (repo-sha 기준)",
  "external": "WebSearch+WebFetch 툴루프 → 출처 [출처:URL]",
  "mixed":    "하위질문 단위로 internal/external 배정 (roadmap 에 표시)",
}[topic_type]

Agent(subagent_type="general-purpose",
      prompt=f"""
Search Agent (DuMate 내부루프) — 1-level 준수, 중첩 에이전트 디스패치 금지:
- 하위질문: <Q>
- 관점 렌즈: <contra성향|astra성향|radix성향|...>
- 선행지식(Copula): <Phase 0 회수결과>
- 툴루프: {TOOLLOOP}
- 네 임무: 하위질문을 미세분해 → 툴루프 → 증거 추출.
- 규칙: 모든 주장 출처 라벨 (topic-type 에 따라 [출처:URL] 또는 [출처:path:line]). 추측은 [추론]. 가짜출처/수치 금지. 도구 결과 없으면 BLOCKED 보고(추측 금지).
- 예산: Grep/Read/WebSearch 호출 ≤ 15회 (초과 시 미해결분만 요약 + BLOCKED 표기, 과소환 금지).
- 산출: 출처포함 요약. 파일로 반환하지 말고 본문에.
""")
```

각 Search Agent는 **내부 툴루프**(topic-type별 툴 → 검증 → 요약 반복). 메인이 결과를 `agents/<perspective>-<qid>.md`로 정리.

- BLOCKED Agent(검색도구 문제) → 사유 확인 후 재지시 또는 "출처확보실패" 표기(가짜출처 금지).

> 게이트: 최소 3/N Agent가 출처포함 results 반환 시 종합 진입 권장. 미달 시 사용자 보고.

```
[Phase 3] Search 완료 → Phase 3.5
```

## PHASE 3.5 — 논리검토 (강제, search 직후 verify 전)

**Search 결과를 받으면 즉시 `Agent(ratio)` 디스패치. 건너뛸 수 없다.**

```python
Agent(subagent_type="gido:ratio", prompt="""
Iterative Review Mode:
- 검토 대상: agents/*.md (Search Agent 산출)
- 검토 기준:
  1. 출처근거 — 모든 주장에 [출처:URL], [추론] 라벨 일치
  2. 갭 — 루브릭 coverage 미충족 영역
  3. 모순 미봉합 — 충돌 은폐 여부
  4. 엣지 — 경계값/예외/시간한정 주장
- MAX_ROUNDS: 5
- 반환: CLEAR TO PROCEED 또는 STUCK + 갭 목록
""")
```

| ratio 반환 | 액션 |
|---|---|
| `CLEAR TO PROCEED` | Phase 4 진행 |
| `STUCK` | 갭 목록 → Phase 3 부분재검색(Iteration +1) 또는 에스컬레이션 |

## PHASE 4 — Verify (루브릭 채점 + 동료검토)

`Agent(veritas)` 디스패치. **리서치 수용기준** 적용(harness:verify cargo게이트 대체).

```python
Agent(subagent_type="gido:veritas", prompt="""
검증 지시 (DuMate 할루시네이션 방어):
- 검사 대상: agents/*.md + 종합초안
- 적용 기준:
  1. source-bias transfer — 출처 편향이 종합으로 전이되었는가
  2. over-association — 관련 없는 사실의 부당 연결
  3. 무출처/미인용 주장 존재 여부
  4. 모순 봉합 — 충돌을 한쪽으로 덮었는가
  5. 루브릭(rubric.md) 대비 채점
- 판정: PASS(루브릭충족·무출처0) / PARTIAL(갭·일부미충족) / FAIL(무출처·미해결모순·할루)
- confidence 배지: 출처다양성·인용충실도·확신정직성·verdict
""")
```

```
PASS    → Complete Gate → Phase 5
PARTIAL → 루브릭 미충족/갭 → Phase 3 부분재검색 (Iteration +1)
FAIL    → 무출처/미해결모순 → Phase 3 타겟 재검색 (Iteration +1)
```

### Iteration Protocol (DuMate re-plan = harness Partial Re-run)

```
Iteration 1: Phase 3 전체 Search → verify → FAIL → 갭/Must-Fix 추출
Iteration 2: Phase 3 PARTIAL(갭 하위질문만) → verify → 결과
Iteration 3: Phase 3 PARTIAL → verify → 결과
3회 FAIL → 에스컬레이션. 동일 Must-Fix 2회 반복 → 즉시 에스컬레이션.
```

## PHASE COMPLETE GATE — verify PASS 시

`roadmap.md` 하위질문을 ✅ 마킹:

```bash
# roadmap.md의 해당 하위질문 체크박스 [ ] → [x]
```

## PHASE 5 — Synthesis + Review + Memory

1. `Agent(summa)` — 4충돌 변증법 종합(합의/모순/사각/핵심긴장, **봉합금지**):

```python
Agent(subagent_type="gido:summa",
      prompt="종합: agents/*.md + review 결과.\n4충돌 구조화: 합의(다수수렴)/모순(진짜충돌,봉합X)/사각(누구도미조사)/핵심긴장(주제를가르는단하나).\n출처 절대 눈락 금지.")
```

2. `Agent(ratio)` review — 반복 패턴 식별.
3. 산출: `report.md`(Markdown 기본) + 옵션 `index.html`.
4. `gido copula index` — findings/출처/결정 지식그래프 색인 (크로스세션 메모리).
5. 메인 스레드가 `.gido/muse/memory.md` **직접 Write** — 학습 패턴(분해전략 효과·출처품질) 축적. (harness Phase 5 선례. `gido muse append`는 CLI 미구현.)
6. 사용자 보고: 핵심긴장 1문장 + verdict + 산출경로(`report.md`).

## 상태 파일 레이아웃

```
.gido/research/<slug>/
├── roadmap.md          # Phase 2 하위질문 graph (= tasks)
├── rubric.md           # Phase 2 품질 루브릭
├── agents/             # Phase 3 Search Agent 산출
├── reflection.md       # Phase 3.5 ratio 논리검토
├── synthesis.md        # Phase 5 모순보존 종합
├── review.md           # Phase 4 veritas 검토+루브릭채점+confidence
├── trace.md            # 모든 결정·도구호출 추적 (감사가능성)
├── sources.json        # 통합 출처 (중복제거)
└── report.md           # 최종 (+ 옵션 index.html)
```

## 예산 게이트

하위질문 breadth ≤ 6 · 관점/질문 ≤ 4 · Iteration ≤ 3 · Phase 3.5 ratio rounds ≤ 5 · **Search Agent당 툴호출(Grep/Read/WebSearch) ≤ 15** · 깊이=이중수준 고정. 위반 시 사용자 보고 후 진행(자동확장 금지).

## HARD 규칙

1. **출처 없는 단언 금지** — `[출처:URL]` (external) 또는 `[출처:path:line]` (internal, `RUN_DIR/repo-sha` 기준에서만 검증 가능). 추론은 `[추론]`. 가짜출처/수치 금지.
2. **동료검토(veritas) 없이 최종화 금지** — DuMate 할루 방어.
3. **수치 정확** — claim drift 금지.
4. **모순 봉합 금지** — summa는 합의/모순/사각/핵심긴장 보존.
5. **감사 가능** — 모든 결정 trace.md + Copula 색인.
6. **1-level 준수** — Search Agent 내부 툴루프만, 중첩 디스패치 금지.

## 에스컬레이션 (유일한 중단 사유)

| 조건 | 액션 |
|---|---|
| verify 3회 연속 FAIL | 상태+원인+선택지 3가지 제시 |
| 동일 Must-Fix 2회 반복 | 접근방식 재검토 요청 |
| 파괴적 판단 | 한 문장 확인 요청 |
| 주제 불명확 | 한 문장 명확화 요청 (1회) |

## 출처 / 계보 (정직성)

- **DuMate-DeepResearch** (chatpaper ca3f4566, 2026-06-05) — 재귀 검색 + 루브릭 추론. 3메커니즘 원본.
- **Stanford STORM** (Shao et al. NAACL 2024, arXiv 2402.14207) — 다관점 질문 + 출처 grounding. 논문 수치: 조직성 +25% / coverage +10% (FreshWiki). "25% 더 똑똑"은 claim drift.
- **GIDO harness** — 오케스트레이션 구조·에이전트·Iteration Protocol 재사용.
- 본 스킬은 DuMate/STORM의 **재해석**(재구현 아님).
