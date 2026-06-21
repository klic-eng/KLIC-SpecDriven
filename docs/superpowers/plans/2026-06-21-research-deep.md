# gido:research:deep Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stanford STORM 다관점 출처 grounding + DuMate-DeepResearch 재귀 검색/루브릭 추론을 결합한 네이티브 딥리서치 스킬 `gido:research:deep` 를 GIDO 플러그인에 추가.

**Architecture:** harness 정렬 메인스레드 오케스트레이션. 1-level 디스패치 준수(메인이 모든 에이전트 직접 디스패치). philosophical 에이전트(contra/radix/astra/lex/summa/ratio/veritas) 재사용, 병렬 Search Agent(general-purpose)가 각자 내부 WebSearch 루프, Copula 지식그래프 + MUSE memory.md 직접 Write. cmux/Python/외부CLI 의존 0.

**Tech Stack:** Markdown 스킬 + GIDO 플러그인 규격(skills/commands/agents). 에이전트 디스패치는 Claude Code Agent 도구. CLI: `gido copula search/index`.

## Global Constraints

- **네이티브만**: cmux·Python·python3·외부CLI(claude/codex/kimi) 의존 금지. grep으로 0 검증.
- **1-level 디스패치**: Search Agent는 내부 WebSearch 툴루프만. 중첩 Agent 디스패치 금지.
- **name 규격**: `skills/research/deep/SKILL.md` → `name: gido:research:deep`. `commands/research/deep.md` → `name: gido:research:deep`. `research/` 루트 SKILL.md 금지.
- **출처 규칙**: 무출처 단언 금지. `[출처:URL]`, 추론은 `[추론]`. 가짜출처/수치 금지.
- **재사용 자산**: contra/radix/astra/lex/summa/ratio/veritas(전부 `model: sonnet`), `gido copula search/index`(진짜 CLI), `.gido/muse/memory.md` 직접 Read/Write.
- **비재사용(정정됨)**: harness:triage(spec/feature/ux 전용→메인 인라인), `gido muse append/inject-context`(CLI 미구현→직접 Write).
- **7-place 동기화**: `GIDO/scripts/sync-plugin.sh` 로 자동화. `check-plugin-drift.sh` PASS 필수.
- **설계 원본**: `docs/superpowers/specs/2026-06-21-research-deep-design.md` (commit e055e1e).

---

## File Structure

| 파일 | 책임 | 생성/수정 |
|---|---|---|
| `GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md` | 메인 오케스트레이터. Phase 0-5, DuMate 매핑, HARD 규칙, 상태레이아웃 | Create |
| `GIDO/marketplace/plugins/gido/commands/research/deep.md` | 슬래시 커맨드 진입점(`/gido:research:deep`) | Create |
| `.gido/plugins/gido/skills/research/deep/SKILL.md` | 미러 | sync-plugin.sh 자동 |
| `.gido/plugins/gido/commands/research/deep.md` | 미러 | sync-plugin.sh 자동 |
| `~/.claude/plugins/cache/.../skills+commands/research/` | Claude Code 캐시 | sync-plugin.sh 자동 |

신규 에이전트 정의 없음. 신규 Rust 코드 없음.

---

## Task 1: 메인 오케스트레이터 SKILL.md 작성

**Files:**
- Create: `GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md`

**Interfaces:**
- Produces: 스킬 `gido:research:deep` (메인스레드 오케스트레이터). harness SKILL.md 패턴 계승. Agent 디스패치 대상: contra/radix/astra/lex/summa/ratio/veritas + general-purpose(Search Agent).
- Consumes: `gido copula search/index` CLI, `.gido/muse/memory.md`, `.gido/research/<slug>/` 상태디렉토리.

- [ ] **Step 1: 디렉토리 생성 + SKILL.md 작성**

Run:
```bash
mkdir -p /Users/yong/DEV/KLIC-SpecDriven/GIDO/marketplace/plugins/gido/skills/research/deep
```

`GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md` 에 아래 전체 내용 작성:

````markdown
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

> 게이트: 주제 1줄 + 모드 + RUN_DIR 확정 시 Phase 1.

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
[harness] Phase 2 완료 → Phase Gate
```

## PHASE GATE

`roadmap.md` 하위질문 의존성 확인. 선행 미완료 시 STOP (harness Phase Gate 동일).

## PHASE 3 — Search (병렬, DuMate 내부루프)

roadmap 각 (하위질문 × 배정 관점) → `Agent(general-purpose)` **병렬** 디스패치.

```python
# 예: 3개 하위질문 × 관점 → 한 메시지에 N개 Agent 호출 (병렬)
Agent(subagent_type="general-purpose",
      prompt="""
Search Agent (DuMate 내부루프) — 1-level 준수, 중첩 에이전트 디스패치 금지:
- 하위질문: <Q>
- 관점 렌즈: <contra성향|astra성향|radix성향|...>
- 선행지식(Copula): <Phase 0 회수결과>
- 네 임무: 하위질문을 미세분해 → WebSearch → WebFetch(출처 신뢰성 검증) → 증거 추출.
- 규칙: 모든 주장 [출처:URL]. 추측은 [추론]. 가짜출처/수치 금지. 검색 도구 없으면 BLOCKED 보고(추측 금지).
- 산출: 출처포함 요약. 파일로 반환하지 말고 본문에.
""")
```

각 Search Agent는 **내부 툴루프**(WebSearch→WebFetch→검증→요약 반복). 메인이 결과를 `agents/<perspective>-<qid>.md`로 정리.

- BLOCKED Agent(검색도구 문제) → 사유 확인 후 재지시 또는 "출처확보실패" 표기(가짜출처 금지).

> 게이트: 최소 3/N Agent가 출처포함 results 반환 시 종합 진입 권장. 미달 시 사용자 보고.

```
[Phase 3] Search 완료 → Phase 3.5
```

## PHASE 3.5 — 논리검토 (강제, build 직후 verify 전)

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
      prompt="종합: agents/*.md + review 결과.\n4충돌 구조화: 합의(다수수렴)/모순(진짜충돌,봉합X)/사각(누구도미조사)/핵심긴장(주제를가르는단하나).\n출처 절대 누락 금지.")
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

하위질문 breadth ≤ 6 · 관점/질문 ≤ 4 · Iteration ≤ 3 · Phase 3.5 ratio rounds ≤ 5 · 깊이=이중수준 고정. 위반 시 사용자 보고 후 진행(자동확장 금지).

## HARD 규칙

1. **출처 없는 단언 금지** — `[출처:URL]`, 추론은 `[추론]`. 가짜출처/수치 금지.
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
````

- [ ] **Step 2: frontmatter·구조 검증**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
head -20 GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md | grep -E "^name:|^category:"
test ! -f GIDO/marketplace/plugins/gido/skills/research/SKILL.md && echo "OK: research/ 루트 SKILL.md 없음"
```
Expected: `name: gido:research:deep`, `category: research`, `OK: research/ 루트 SKILL.md 없음`.

- [ ] **Step 3: 내용 불변량 grep 검증 (cmux/Python/외부CLI 0)**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
hits=$(grep -ciE "cmux|python3?|claude --|codex --|kimi -y|--dangerously-skip|--dangerously-bypass" GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md)
echo "금지 패턴 hit: $hits"
test "$hits" = "0" && echo "OK: 네이티브 순수"
```
Expected: `금지 패턴 hit: 0`, `OK: 네이티브 순수`.

- [ ] **Step 4: 에이전트 참조 무결성 (dispatch 대상 전부 실존)**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
for a in contra radix astra lex summa ratio veritas; do
  test -f "GIDO/marketplace/plugins/gido/agents/$a.md" && echo "OK $a" || echo "MISSING $a"
done
grep -oE 'subagent_type="gido:[a-z:]+"' GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md | sort -u
```
Expected: contra/radix/astra/lex/summa/ratio/veritas 전부 `OK`. dispatch 대상 목록 출력.

- [ ] **Step 5: Commit**

```bash
cd /Users/yong/DEV/KLIC-SpecDriven
git add GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md
git commit -m "feat(research): add gido:research:deep orchestrator skill

DuMate two-level + STORM multi-perspective, harness-aligned.
Phases 0-5, reuses philosophical agents + Copula + MUSE.

Confidence: high
Scope-risk: low (new skill, no core change)

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 2: 슬래시 커맨드 진입점 작성

**Files:**
- Create: `GIDO/marketplace/plugins/gido/commands/research/deep.md`

**Interfaces:**
- Consumes: Task 1의 스킬 `gido:research:deep`.
- Produces: `/gido:research:deep <topic>` 커맨드 진입.

- [ ] **Step 1: 디렉토리 생성 + deep.md 작성**

Run:
```bash
mkdir -p /Users/yong/DEV/KLIC-SpecDriven/GIDO/marketplace/plugins/gido/commands/research
```

`GIDO/marketplace/plugins/gido/commands/research/deep.md` 작성:

````markdown
---
name: gido:research:deep
description: DuMate 재귀 딥리서치 - 다관점 출처 grounding + 루브릭 검증. /gido:research:deep <topic>
category: research
arguments:
  - name: topic
    description: 연구 주제 (자연어)
    required: true
    type: string
examples:
  - command: /gido:research:deep "바이브코딩 수익화 현실"
    description: 다관점 재귀 딥리서치 실행
related:
  - gido:research:deep
---

# /gido:research:deep

`gido:research:deep` 스킬을 실행한다. 메인 스레드가 Phase 0-5(triage→plan→search→verify→review)를 직접 오케스트레이션.

**사용**: `/gido:research:deep <topic>` — 주제를 인자로 전달. 스킬 본문의 지시를 그대로 따른다.

자세한 파이프라인/규칙은 `skills/research/deep/SKILL.md` 참조.
````

- [ ] **Step 2: name 필드·참조 검증**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
grep -E "^name:" GIDO/marketplace/plugins/gido/commands/research/deep.md
test -f GIDO/marketplace/plugins/gido/commands/research/SKILL.md && echo "WARN: 루트 SKILL.md 존재" || echo "OK"
```
Expected: `name: gido:research:deep`, `OK`.

- [ ] **Step 3: Commit**

```bash
cd /Users/yong/DEV/KLIC-SpecDriven
git add GIDO/marketplace/plugins/gido/commands/research/deep.md
git commit -m "feat(research): add /gido:research:deep slash command entry

Confidence: high
Scope-risk: low

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 3: 7-place 동기화 + drift 검증

**Files:**
- Sync: `GIDO/marketplace/plugins/gido/{skills,commands}/research/` → `.gido/plugins/gido/` (mirror) → `~/.claude/plugins/cache/...` (cache) → `~/.claude/commands/gido` (global).

**Interfaces:**
- Consumes: Task 1, 2 산출 파일.
- Produces: 7-place 전 동기화. `check-plugin-drift.sh` PASS.

- [ ] **Step 1: sync-plugin.sh 실행**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven/GIDO && bash scripts/sync-plugin.sh 2>&1 | tail -15
```
Expected: `✓ skills/`, `✓ commands/` 동기화 메시지 + `~/.claude/commands/gido` 심링크 + stale cache 제거 메시지. 에러 없음.

- [ ] **Step 2: drift 검증 (source↔mirror 0 diff)**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven/GIDO && bash scripts/check-plugin-drift.sh && echo "DRIFT: NONE" || echo "DRIFT: DETECTED"
```
Expected: `DRIFT: NONE` (종료코드 0).

- [ ] **Step 3: 미러·캐시에 research 파일 실존 확인**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
test -f .gido/plugins/gido/skills/research/deep/SKILL.md && echo "OK mirror skill"
test -f .gido/plugins/gido/commands/research/deep.md && echo "OK mirror cmd"
find ~/.claude/plugins/cache -path "*research/deep/SKILL.md" 2>/dev/null | head -1
```
Expected: `OK mirror skill`, `OK mirror cmd`, 캐시 경로 1행 출력.

- [ ] **Step 4: Commit (미러 변경분)**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
git add .gido/plugins/gido/skills/research/ .gido/plugins/gido/commands/research/
git commit -m "chore(research): sync research skill to .gido mirror

Confidence: high
Scope-risk: low

Co-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>"
```

---

## Task 4: 종합 검증 + 스모크

**Files:**
- Verify only (no edits).

- [ ] **Step 1: 전체 불변량 grep (skill + command 양쪽)**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
for f in GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md GIDO/marketplace/plugins/gido/commands/research/deep.md; do
  h=$(grep -ciE "cmux|python3?|--dangerously-" "$f"); echo "$f hits=$h"
done
```
Expected: 양쪽 `hits=0`.

- [ ] **Step 2: DuMate 3메커니즘 문서화 존재 확인**

Run:
```bash
cd /Users/yong/DEV/KLIC-SpecDriven
f=GIDO/marketplace/plugins/gido/skills/research/deep/SKILL.md
grep -c "동적계획\|재귀 이중수준\|루브릭" "$f"
grep -cE "Agent\(subagent_type=\"gido:(contra|radix|astra|lex|summa|ratio|veritas)\"\)" "$f"
grep -cE "gido copula (search|index)" "$f"
grep -c "memory.md" "$f"
```
Expected: 각 ≥1 (3메커니즘·7에이전트 dispatch·copula·MUSE 직접Write 모두 문서화됨).

- [ ] **Step 3: 커맨드 글로벌 노출 스모크**

Run:
```bash
ls -la ~/.claude/commands/gido 2>/dev/null | head -1
find ~/.claude/plugins/cache -name "deep.md" -path "*research*" 2>/dev/null | head
```
Expected: `~/.claude/commands/gido` 심링크 존재 + research/deep.md 캐시 확인.

- [ ] **Step 4: 최종 보고**

```
## gido:research:deep 구현 완료

### 산출
- skills/research/deep/SKILL.md (메인 오케스트레이터)
- commands/research/deep.md (슬래시 진입)
- 7-place 동기화 완료, drift NONE

### 검증
- cmux/Python/외부CLI 의존: 0 (grep)
- DuMate 3메커니즘·7에이전트·Copula·MUSE: 문서화됨
- check-plugin-drift.sh: PASS
- 글로벌 커맨드 노출: 확인

### 설계 대비 정정 반영
- Phase 1: harness:triage 비재사용 → 메인 인라인
- Phase 0/5: gido muse append 비구현 → memory.md 직접 Write
```

- [ ] **Step 5: (선택) dry-run 스모크 — report.md 구조만 검증(실제 웹검색 X)**

> 주의: 이 단계는 실제 WebSearch/에이전트 디스패치를 수반. 사용자 승인 시에만.
> `/gido:research:deep "샘플 주제"` 를 1회 실행하여 Phase 0-5 가시적 통과 + `.gido/research/<slug>/report.md` 생성 + 무출처 grep = 0 확인. 비용 큼 → 기본 생략.

---

## Self-Review (plan 작성자 자체점검)

**1. Spec coverage**: spec §4.2 Phase 0-5 → Task 1 SKILL.md 전 단계 포함. §4.4 타당성 정정(harness:triage→인라인, muse→직접Write) → Task 1 Phase 1/5 + Global Constraints 반영. §10 7-place → Task 3. §12 검증기준 → Task 1/4 단계. ✅ 커버.

**2. Placeholder scan**: "TBD/TODO/구현 나중" 없음. 모든 코드 블록에 실제 내용. ✅.

**3. Type consistency**: 에이전트명(contra/radix/astra/lex/summa/ratio/veritas) 전 태스크 일치. `gido:research:deep` name 전 파일 일치. 상태파일명(roadmap/rubric/agents/reflection/synthesis/review/trace/sources/report) Task 1 내 + spec §6 일치. ✅.
