# 설계: `gido:research:deep` — DuMate 다중에이전트 재귀 딥리서치 스킬

- **날짜**: 2026-06-21
- **상태**: 설계 승인 대기 → 구현 계획(writing-plans) 전환
- **유형**: 신규 스킬 (plugin category `research`)

## 1. 개요

Stanford **STORM**(다관점 질문 + 출처 grounding) 개념과 **DuMate-DeepResearch**(arXiv 2026, 재귀 검색 + 루브릭 기반 추론 다중에이전트) 방법론을 결합한 **네이티브 딥리서치 스킬**. `backup/storm-research.zip` 의 cmux+Python 구조(비현실적)를 버리고, GIDO 기존 harness 워크플로우 구조 + philosophical 에이전트 + Copula/MUSE 인프라를 재사용해 구현.

**한 줄**: 주제 → harness 정렬 파이프라인(triage→plan→search→verify→review) → 출처 강제 다관점 재귀 검색 → 모순 보존 종합 → 루브릭 기반 검증 → 마크다운 리포트 + Copula/MUSE 메모리 축적.

## 2. 배경 — 왜 다시 만드는가

### 2.1 기존 storm-research의 구조적 문제 (backup)

| 문제 | 상세 |
|---|---|
| **cmux 하드 의존** | `CMUX_WORKSPACE_ID` + claude/codex/kimi CLI 3종 + `--dangerously-skip-permissions` 기동. Claude Code 세션에서 동작 불가. 비현실적. |
| **Python 혼입 (cmux glue)** | `lib.sh`/`dispatch-soul.sh`의 `python3` heredoc 4곳 = 전부 bash 한계 회피 glue: (a) `pane-refs.json` JSON read/write (bash가 JSON 못 다룸), (b) `soul-brief.md.tmpl` 템플릿 렌더 (bash 문자열치환이 한글/특수문자 깨짐). `assemble.py`(dist)는 샘플 1회성 조립. **연구 로직 아님** — cmux+bash 부산물. 네이티브(Agent 디스패치+Write)는 둘 다 불필요 → Python 의존 0. |
| **평행 1레벨** | 5 영혼 단일 팬아웃. 재귀 분해 없음. DuMate의 recursive two-level 부재. |
| **비플러그인** | 글로벌 심링크 5개. GIDO 플러그인 규격(`skills/cat/SKILL.md`, `name: gido:*`) 미준수. |

### 2.2 DuMate-DeepResearch 핵심 (논문: chatpaper ca3f4566, 2026-06-05)

3 메커니즘 + Agent Core/Tool Ecosystem 분리(모든 결정 추적 가능 = 감사성):

1. **그래프 기반 동적 계획** — 로드맵 coarse→fine 확장, reflection/re-planning/backtracking/병렬 분기로 지속 수정
2. **재귀 이중수준 실행** — 복잡 하위작업을 자체 계획루프 도는 내부 Search Agent에 위임. 노이즈 검색 격리, 장기실행 안정화
3. **루브릭 기반 test-time 최적화** — 작업별 품질기준 동적 생성 → 증거기반 종합 + 적응형 중단의 실시간 추론 비계

### 2.3 GIDO harness = DuMate 오케스트레이션 등가물

harness 이미 동일 패턴 보유 → **재발명 금지, 정렬·재사용**:

| DuMate | harness 등가 |
|---|---|
| Agent Core(계획/스케줄) | harness Phase 2 Plan: `contra→{radix‖astra‖lex}→summa` |
| 동적계획(reflection/re-plan) | harness Iteration Protocol(verify FAIL→Partial Re-run) |
| 내부 Search Agent | harness Phase 3 (메인 병렬디스패치) |
| 루브릭 stop | harness Phase 4 verify(veritas PASS/PARTIAL/FAIL) |
| 감사성 | harness Phase 0 감사 + trace |
| 학습 | harness Phase 5 review(ratio→MUSE) |

## 3. 목표 / 비목표

### 목표
- 네이티브 구현: cmux·Python·외부CLI 의존 0. Agent 서브에이전트 + WebSearch/WebFetch만
- DuMate 3메커니즘을 harness Phase 구조에 충실히 매핑
- 기존 자산 재사용: philosophical 에이전트(contra/radix/astra/lex/summa/ratio/veritas) + Copula(지식그래프) + MUSE(학습). 신규 에이전트 정의 0
- 감사 가능: 모든 결정·출처·도구호출 추적(trace.md + Copula 색인)
- GIDO 플러그인 규격 준수 + 7-place 동기화

### 비목표 (v1)
- `/gido:harness` 메인 라우터 통합 (research 트랙 추가) — future work
- 임의 깊이 재귀 트리 (DuMate 이중수준 고정, 깊이 2)
- `gido harness seal/check` lex 강제 연동 — v1은 SKILL.md 규칙만
- 다중 스킬 분할 — 메인 `research:deep` 1개만
- HTML 기본 — Markdown 기본, HTML 옵션

## 4. 아키텍처

### 4.1 핵심 제약: 1-level 디스패치

harness SKILL.md 명시 제약 준수: *"서브에이전트 내부에서 다시 서브에이전트 디스패치 불가(Claude Code 1단계 한계). 모든 persona 디스패치는 메인 스레드에서"*.

→ DuMate "재귀 이중수준" 구현:
- **외부루프**: 메인 스레드(`research:deep` SKILL = Agent Core)가 모든 에이전트 직접 디스패치
- **내부루프**: 각 Search Agent(general-purpose 서브에이전트)가 **스스로** WebSearch→WebFetch→검증→요약 툴루프 반복. **중첩 에이전트 디스패치 아님**(툴 반복 = 재귀의 본질, 1-level 존중)

### 4.2 DuMate → harness Phase 매핑 (확정)

| Harness Phase | 리서치 적응 | DuMate 메커니즘 | 재사용 에이전트/인프라 |
|---|---|---|---|
| **0 감사** | 기존 연구·Copula 지식 확인 → NEW/EXTEND/RESUME 분기 | — | main + `gido copula search <topic>` + Read `.gido/muse/memory.md` |
| **1 Triage** | 연구유형 분류(탐색/비교/심층/모순해명) + 범위·기간·지역·관심각도 확정 | task 이해 | **메인 인라인** (harness:triage는 spec/feature/ux 전용이라 재사용 불가) |
| **2 Plan** | 로드맵(하위질문 graph, coarse→fine) + **루브릭 생성**(coverage/출처유형/깊이/모순허용) | **동적계획 + 루브릭 생성** | `contra`(직렬,위험) → `{radix‖astra‖lex}`(병렬) → `summa`(직렬,통합) [harness:plan 패턴] |
| **Phase Gate** | 선행 하위질문 완료 확인 | — | `roadmap.md` = tasks |
| **3 Search** | 각 (하위질문 × 관점) 병렬 Search Agent 디스패치. 각자 내부 WebSearch루프 | **재귀 이중수준(내부루프)** | `general-purpose`×N(페르소나주입) + Copula 조회 + WebSearch/WebFetch |
| **3.5 논리검토** | 출처근거·갭·루브릭 미충족 점검 (강제, 최대 5회) | reflection | `ratio` |
| **4 Verify** | 동료검토(source-bias/over-association/미인용/모순봉합) + 루브릭 채점 → PASS/PARTIAL/FAIL | **루브릭 stop + 할루시네이션 방어** | `veritas` (리서치 수용기준 부여) |
| **Complete Gate** | `roadmap.md` 하위질문 ✅ 마킹 | — | roadmap.md |
| **5 Review** | 패턴축적 → Copula 색인 + MUSE 추가 | learning | `ratio` + `gido copula index` + 메인 직접 Write `.gido/muse/memory.md` (harness Phase 5 선례) |

### 4.3 트랙 특화 원칙

- harness:build(corpus/TDD)·harness:verify(cargo게이트)는 **코드 대상** → 리서치 재사용 X
- 대신 veritas에게 **리서치 수용기준**(루브릭 만족도·출처근거·모순보존)을 verify 기준으로 부여
- philosophical 에이전트(contra/radix/astra/lex/summa/ratio/veritas)는 도메인무관 추론 → 직접 재사용

### 4.4 타당성 검증 결과 (재사용 의존성 실존·역량 감사)

설계가 의존하는 자산 전수 감사 (2026-06-21):

| 의존 자산 | 검증 | 결과 |
|---|---|---|
| contra/radix/astra/lex/summa/ratio/veritas 에이전트 | 파일 실존, frontmatter 확정 | ✅ 전부 `model: sonnet`, tools 문서화. radix+astra는 WebSearch 보유 (Search Agent 겸용 가능) |
| `gido copula search/index` | cli.rs:413-427, CopulaAction | ✅ 진짜 CLI |
| general-purpose 서브에이전트 | Claude Code 내장 | ✅ WebSearch/WebFetch 보유 |
| 1-level 메인 오케스트레이션 | harness SKILL.md 명시 | ✅ 선례 존재, research 동일 패턴 |
| **harness:triage** | agents/harness-triage.md 분류 트랙 | ❌ spec/feature/ux 전용, research 트랙 없음 → **Phase 1 메인 인라인으로 정정** |
| **`gido muse append`/`inject-context`** | MuseCommand enum (src/commands/muse/mod.rs) | ❌ Append/Inject variant 없음, CLI 미구현 → **memory.md 직접 Write로 정정** (harness Phase 5 선례) |

> 2건의 비현실적 의존 발견·정정 완료. 잔여 의존 전부 실존·역량 확보됨.

## 5. 파이프라인 상세

### Phase 0 — 감사 + 셋업
1. `git status`, `.gido/research/` 기존 run 확인 → 모드 분기(NEW/EXTEND/RESUME)
2. `gido copula search <topic>` → 기존 지식그래프 지식 회수 (Planner 입력)
3. Read `.gido/muse/memory.md` → 학습된 리서치 패턴 참조 (inject-context는 CLI 미구현이라 직접 Read)
4. 주제 모호시 **1회만** 재질문(범위·기간·지역·관심각도). slug 결정(kebab)
5. `RUN_DIR=.gido/research/<slug>/` 생성

> 게이트: 주제 1줄 + 모드 + RUN_DIR 확정 시 Phase 1 진입

### Phase 1 — Triage (메인 인라인)
- **메인 스레드가 직접** 연구유형 분류: 탐색(개관)/비교/심층(단일 심층)/모순해명(갈등 분석). + 범위·기간·지역·관심각도 확정
- **harness:triage 재사용 불가** — 해당 에이전트는 spec/feature/ux 트랙만 분류(`.gido/specs/`·constitution 검사), research 트랙 없음
- 완료기준(루브릭 시드) 정의 → Phase 2 입력

### Phase 2 — Plan (로드맵 + 루브릭)
harness:plan 3-step 패턴:
1. `Agent(contra)` 직렬 — 주제 리스크/편향/모순소지 카탈로그
2. `{Agent(radix) ‖ Agent(astra) ‖ Agent(lex)}` 병렬 — 보수적 본질 / 10X 관점 / 원칙·기준 (한 메시지 3호출)
3. `Agent(summa)` 직렬 — 통합 → **연구 로드맵**(하위질문 graph: ID·의존성·관점배정) + **루브릭 시드**(coverage 기준·필수 출처유형·깊이·모순허용역치)

산출: `roadmap.md`(graph) + `rubric.md`

### Phase Gate
- `roadmap.md` 하위질문 의존성 확인. 선행 미완료 시 STOP (harness Phase Gate 동일)

### Phase 3 — Search (병렬, DuMate 내부루프)
- roadmap 각 하위질문 × 배정된 관점 → `Agent(general-purpose)` 병렬 디스패치
- 각 Search Agent 브리프: 하위질문 + 관점 렌즈(contra성향/astra성향/radix성향/...) + Copula 회수지식 + 출처근거 규칙
- 각 Agent **내부 툴루프**(1-level 존중): 하위질문 미세분해 → WebSearch → WebFetch(출처 신뢰성 검증) → 증거 추출(`[출처:URL]`) → 요약. 추측은 `[추론]` 라벨
- 산출: `agents/<perspective>-<qid>.md`
- BLOCKED Agent(검색도구 문제) → capture 후 재지시 또는 "출처확보실패" 표기(가짜출처 금지)

> 게이트: 최소 M/N Agent가 출처포함 results 반환 시 종합 진입 권장 (기본 M=3)

### Phase 3.5 — 논리검토 (강제)
- `Agent(ratio)` 디스패치 (Iterative Review Mode, MAX_ROUNDS=5)
- 검토기준: (1) 출처근거 일치 (2) 엣지/갭 (3) 모순 미봉합 (4) 루브릭 미충족 영역
- `CLEAR TO PROCEED` → Phase 4 / `STUCK` → 에스컬레이션

### Phase 4 — Verify (루브릭 채점 + 동료검토)
- `Agent(veritas)` 디스패치. 리서치 수용기준 적용:
  - source-bias transfer 점검 (DuMate 할루방어)
  - over-association(부당 연결) 점검
  - 미인용 주장 / 모순 봉합 여부
  - 루브릭(Phase 2) 대비 채점
- 판정: **PASS**(루브릭 충족·무출처0) / **PARTIAL**(갭·루브릭 일부미충족) / **FAIL**(무출처·미해결모순·할루)
- confidence 배지: 출처다양성·인용충실도·확신정직성·verdict

### Iteration Protocol (DuMate re-plan = harness Partial Re-run)
- PASS → Complete Gate → Phase 5
- PARTIAL → 루브릭 미충족/갭 하위질문만 **부분재검색**(Search Agent PARTIAL 재디스패치, Iteration +1)
- FAIL → 무출처/미해결모순 타겟 재검색
- 최대 3회, 동일 Must-Fix 2회 반복 시 에스컬레이션

### Phase 5 — Synthesis + Review + Memory
1. `Agent(summa)` — 4충돌 변증법 종합: 합의/모순/사각/핵심긴장 (봉합금지). 산출 `synthesis.md`
2. `Agent(ratio)` review — 반복 패턴 식별
3. 산출: `report.md`(Markdown 기본) + 옵션 `index.html`
4. `gido copula index` — findings/출처/결정 지식그래프 색인 (크로스세션 메모리)
5. 메인 스레드가 `.gido/muse/memory.md` **직접 Write** — 학습 패턴(분해전략 효과·출처품질) 축적. harness Phase 5 선례 동일 방식 (`gido muse append`는 CLI 미구현, variant 없음)
6. 사용자 보고: 핵심긴장 1문장 + verdict + 산출경로

## 6. 상태 파일 레이아웃

```
.gido/research/<slug>/
├── roadmap.md          # Phase 2 연구 로드맵 (하위질문 graph, = tasks)
├── rubric.md           # Phase 2 품질 루브릭 (수용기준)
├── agents/             # Phase 3 각 Search Agent 산출
│   ├── contra-q1.md
│   ├── astra-q2.md
│   └── ...
├── reflection.md       # Phase 3.5 ratio 논리검토
├── synthesis.md        # Phase 5 모순보존 종합
├── review.md           # Phase 4 veritas 검토 + 루브릭 채점 + confidence
├── trace.md            # 모든 결정·도구호출 추적 (감사가능성)
├── sources.json        # 통합 출처 (중복제거, 자동 수확)
└── report.md           # 최종 (옵션 index.html)
```

## 7. DuMate 3메커니즘 ↔ 구현 검증

| DuMate 메커니즘 | 구현 위치 | 검증 |
|---|---|---|
| 그래프 동적계획 (reflection/re-plan/backtrack/병렬분기) | Phase 2 roadmap.md(graph) + Iteration Protocol(PARTIAL 재검색) | roadmap.md 의존성 graph 존재 + Iteration 로그 trace.md |
| 재귀 이중수준 (내부 Search Agent 자기루프) | Phase 3 general-purpose 내부 WebSearch 툴루프 | 각 agents/*.md에 다중 출처 + 검증흔적 (1-level 위반 없음) |
| 루브릭 test-time 최적화 (adaptive stop) | Phase 2 rubric.md + Phase 4 veritas 채점 PASS/PARTIAL/FAIL | rubric.md 기준 존재 + review.md 채점결과 + stop 판정 |

## 8. 예산 게이트 (비용 통제)

- 하위질문 breadth ≤ 6
- 관점/질문 ≤ 4
- re-plan(Iteration) 라운드 ≤ 3 (harness 동일)
- Phase 3.5 ratio rounds ≤ 5 (harness 동일)
- 깊이 = 이중수준 고정 (외부계획 + 내부검색루프). 임의 depth 아님
- 게이트 위반 시 사용자 보고 후 진행 (자동 확장 금지)

## 9. HARD 규칙 (STORM 계승 + DuMate 강화)

1. **출처 없는 단언 금지** — 모든 주장 `[출처:URL]`, 추론은 `[추론]`. 가짜출처·가짜수치 금지
2. **동료검토(veritas) 없이 최종화 금지** — DuMate 할루시네이션 방어
3. **수치 정확** — claim drift 금지 (provenance: "조직성 +25%" not "25% 더 똑똑")
4. **모순 봉합 금지** — summa는 합의/모순/사각/핵심긴장 보존
5. **감사 가능** — 모든 결정 trace.md + Copula 색인. 도구호출 추적 가능
6. **1-level 준수** — Search Agent는 내부 툴루프만, 중첩 에이전트 디스패치 금지

## 10. 플러그인 파일 구조 (7-place 동기화, fde 동일 패턴)

### 신규 파일 (메인 1개 + 커맨드 1개)
```
GIDO/marketplace/plugins/gido/
├── skills/research/
│   └── deep/SKILL.md              # name: gido:research:deep (메인 오케스트레이터)
└── commands/research/
    └── deep.md                    # name: gido:research:deep (슬래시 커맨드 진입)
```

### 7-place 동기화 (research:* 수정 시)
```
GIDO/marketplace/plugins/gido/skills/research/       ← 개발 원본
GIDO/marketplace/plugins/gido/commands/research/     ← 개발 원본
.gido/plugins/gido/skills/research/                  ← 미러
.gido/plugins/gido/commands/research/                ← 미러
~/.claude/plugins/cache/.../skills/research/         ← Claude Code 캐시
~/.claude/plugins/cache/.../commands/research/       ← Claude Code 캐시
~/.claude/plugins/cache/.../.claude-plugin/skills/research/
```

### 재사용(수정 X)
- philosophical 에이전트: contra/radix/astra/lex/summa/ratio/veritas (전부 실존, `model: sonnet`, tools 문서화. radix+astra는 WebSearch 보유)
- Copula CLI: `gido copula search/index` (cli.rs:413-427 검증됨)
- MUSE 메모리: `.gido/muse/memory.md` 직접 Read/Write (harness Phase 5 선례. `gido muse append`/`inject-context`는 CLI 미구현)
- **harness:triage는 재사용 불가** (spec/feature/ux 전용, research 트랙 없음) → Phase 1 메인 인라인
- **신규 에이전트 정의 없음**

### name 필드 규격 (CLAUDE.md 준수)
- `skills/research/deep/SKILL.md` → `name: gido:research:deep`
- `commands/research/deep.md` → `name: gido:research:deep`
- `research/` 루트 SKILL.md 금지 (하위 탐색 차단)

## 11. v1 범위 / Future Work

### v1 (본 설계)
- 메인 `research:deep` SKILL 1개 + 커맨드 1개
- DuMate 이중수준, 네이티브, harness 정렬(독립)
- 규칙 기반 출처근거 보장 (lex/seal 미연동)
- Markdown 기본 산출, HTML 옵션

### Future Work (명시적 제외)
- `/gido:harness` 라우터 통합: Phase 3 research 트랙 + triage 연구요청 인식
- `gido harness seal/check` lex 강제: 루브릭/출처근거 SHA-256 실링 + precondition gate
- stage 스킬 분할: research:plan / research:search (재사용성 필요시)
- 임의 깊이 재귀 트리 (다중재귀 확장)

## 12. 검증 기준 (완료 판정)

- [ ] `gido:research:deep` 스킬이 7-place 모두 동기화됨 (check-plugin-drift.sh PASS)
- [ ] Phase 0-5 전 단계 trace.md에 기록됨 (감사가능성)
- [ ] 샘플 주제 1건 실행 → report.md에 무출처 단언 0건 (grep 검증)
- [ ] roadmap.md 하위질문 graph + rubric.md 존재 (DuMate 동적계획 + 루브릭)
- [ ] agents/*.md 각 다중 출처 포함 (이중수준 내부루프 증거)
- [ ] review.md에 루브릭 채점 PASS/PARTIAL/FAIL 존재 (adaptive stop)
- [ ] Copula에 run 색인됨 (`gido copula search`로 회수 가능)
- [ ] 1-level 위반 없음 (Search Agent가 에이전트 디스패치 안 함)
- [ ] cmux·Python·외부CLI 의존 0 (grep으로 0 확인)

## 13. 출처 / 계보 (정직성)

- **DuMate-DeepResearch**: chatpaper ca3f4566-7fa1-4c3c-b27a-9a6e953f8d30 (2026-06-05) — 재귀 검색 + 루브릭 추론 다중에이전트. 본 스킬의 3메커니즘 원본.
- **Stanford STORM**: Shao et al. NAACL 2024, arXiv 2402.14207 — 다관점 질문 + 출처 grounding. 출처근거·모순지도·동료검토 계승.
- **GIDO harness**: 본 repo `skills/harness/` — 오케스트레이션 구조·에이전트·Iteration Protocol 재사용.
- 본 스킬은 DuMate/STORM의 **재해석**(재구현 아님). 논문 수치 인용 시 provenance.md 규칙 준수.
