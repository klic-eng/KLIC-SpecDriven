# GIDO 커맨드 레퍼런스

GIDO 커맨드는 14개 namespace로 구성됩니다. 각 namespace는 명확한 역할 영역을 가지며,
Claude Code 플러그인 커맨드(`/gido:*`)와 CLI 서브커맨드(`gido *`)로 동시에 제공됩니다 (Copula 제외 — CLI 전용).

> 워크플로우(표준 9단계, 도메인별 흐름, MVP 트랙)는 [README.md](../README.md) 참조.

## Namespace 인덱스

| Namespace | 역할 | 커맨드 수 | 주 사용 |
|-----------|------|:---:|---------|
| [`spec`](#spec--스펙-관리) | 스펙 CRUD·검증·인터뷰 | 9 | 모든 도메인 |
| [`code`](#code--코드-생성구현) | TDD·디버깅·리뷰·출하 | 7 | 모든 도메인 |
| [`check`](#check--검증품질-검사) | 품질·보안·규제·합리화 검사 | 6 | 모든 도메인 |
| [`analyze`](#analyze--코드--스펙-분석) | 갭·영향·매핑·리뷰 분석 | 8 | 모든 도메인 |
| [`project`](#project--프로젝트-관리) | 초기화·상태·진행률·워크트리 | 6 | 모든 도메인 |
| [`harness`](#harness--워크플로우-라우터) | 자연어 요청 → 트랙 자동 라우팅 | 8 | 자동화 진입 |
| [`fde`](#fde--프로토타이핑) | UI 프로토타입 생성·검증 | 6 | 디자인 단계 |
| [`sponte`](#sponte--자율-실험-루프) | 가설→실험→판정 자율 루프 | 7 | R&D, 최적화 |
| [`muse`](#muse--자기-개선-엔진) | 코드 패턴 학습·스킬 자동 생성 | 10 | 메타 학습 |
| [`copula`](#copula--지식-그래프) | 지식 그래프 검색·분석 (CLI 전용) | 9 | 지식 축적 |
| [`hooks`](#hooks--이벤트-훅) | 이벤트 훅 등록·실행 | 4 | 자동화 |
| [`util`](#util--유틸리티) | 검색·목록·내보내기 | 3 | 보조 |
| [`quality`](#quality--품질-리포트) | 통합 품질 리포트 | 1 | 거버넌스 |
| [`tools`](#tools--도구-탐색) | 사용 가능 도구·스킬 목록 | 1 | 탐색 |
| [단독 스킬](#단독-스킬-namespace-없음) | 독립 호출 (`gido:` prefix 없음) | 5 | 즉시 호출 |

---

## `spec` — 스펙 관리

EARS + RFC 2119 표기법 기반 스펙 CRUD.

| 커맨드 | 설명 |
|--------|------|
| `/gido:spec:new <name>` | 새 스펙 생성 — 인터랙티브 Q&A (도메인/아키텍처/규제) |
| `/gido:spec:interview` | YC 스타일 제품 질문 → EARS 요구사항 스펙 |
| `/gido:spec:validate` | EARS + RFC 2119 문법 검증 |
| `/gido:spec:edit <name>` | 스펙 편집 |
| `/gido:spec:list` | 스펙 목록 조회 |
| `/gido:spec:status <name>` | 스펙 상태 (draft/review/approved/implemented) |
| `/gido:spec:parse` | 스펙 파싱 (요구사항 추출) |
| `/gido:spec:sync` | 출하 후 스펙↔코드 동기화 |
| `/gido:spec:export <name>` | 스펙 내보내기 |

---

## `code` — 코드 생성/구현

스펙 → TDD → 디버깅 → 리뷰 → 출하 파이프라인.

| 커맨드 | 설명 |
|--------|------|
| `/gido:code:create <spec>` | 스펙 기반 TDD 코드 생성 (RED-GREEN-REFACTOR) |
| `/gido:code:tdd` | TDD 사이클 강제 실행 (RED-GREEN-REFACTOR 프로세스) |
| `/gido:code:debug` | 체계적 디버깅 (가설 → 검증 → 수정) |
| `/gido:code:fix` | 품질 이슈 LLM 자동 수정 |
| `/gido:code:review` | 스펙 준수 기반 코드 리뷰 |
| `/gido:code:analyze` | 코드 구조·의존성·복잡도 분석 |
| `/gido:code:ship` | 검증→게이트→테스트→버전범프→CHANGELOG→PR 전체 파이프라인 |

---

## `check` — 검증/품질 검사

품질 게이트 및 규제 준수 검사.

| 커맨드 | 설명 |
|--------|------|
| `/gido:check:spec [name]` | EARS + RFC 2119 스펙 문법 검증 |
| `/gido:check:quality <path>` | 코드 품질 (복잡도·중복·린트) |
| `/gido:check:security <path>` | OWASP Top 10 보안 취약점 |
| `/gido:check:compliance <file>` | AI 기본법(K-LAW) 준수 |
| `/gido:check:gate` | CI/CD 품질 게이트 통합 |
| `/gido:check:red-flags` | 합리화 패턴 감지 및 차단 ("이번만 TDD 건너뛰자" 같은 위험 신호) |

---

## `analyze` — 코드 ↔ 스펙 분석

스펙과 구현 간의 정합성 분석.

| 커맨드 | 설명 |
|--------|------|
| `/gido:analyze:gap <spec>` | 스펙 대비 미구현 요구사항 |
| `/gido:analyze:impact <spec>` | 스펙 변경 시 코드 영향 범위 |
| `/gido:analyze:diff <spec>` | Git 기반 스펙 변경사항 비교 |
| `/gido:analyze:sync <spec>` | 스펙↔코드 동기화 상태 |
| `/gido:analyze:mapping <spec>` | 스펙↔코드 매핑 현황 |
| `/gido:analyze:reverse <path>` | 기존 코드 → 스펙 역추출 |
| `/gido:analyze:review` | 주간 리뷰 (커밋·진행률·실험 결과) |
| `/gido:analyze:learn <path>` | 코드베이스 → 인터랙티브 HTML 강좌 |

---

## `project` — 프로젝트 관리

GIDO 프로젝트 라이프사이클 관리.

| 커맨드 | 설명 |
|--------|------|
| `/gido:project:init` | `.gido/` 디렉토리 생성 및 초기화 |
| `/gido:project:status` | 프로젝트 스펙·구현·품질 현황 요약 |
| `/gido:project:progress` | 진행률 (기도북) — 티어별 구현 진척도 |
| `/gido:project:implement <spec>` | 티어(MVP/Core/Product/RFP)별 순차 TDD |
| `/gido:project:workflow` | 프로젝트 워크플로우 설정 |
| `/gido:project:worktree` | Git 워크트리 격리 작업 공간 |

---

## `harness` — 워크플로우 라우터

자연어 요청을 triage → plan/build/ux/verify/review → coord 흐름으로 자동 라우팅.

| 커맨드 | 설명 |
|--------|------|
| `/gido:harness <request>` | 진입점 — 요청 분석 후 트랙 자동 선택 |
| `/gido:harness:triage` | 분류 — 사용자 요청을 GIDO 작업 유형으로 분류, 다음 트랙 추천 |
| `/gido:harness:plan` | 설계 — contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리 |
| `/gido:harness:build` | 구현 — corpus/tdd-implementer 패턴으로 테스트 우선 구현 |
| `/gido:harness:ux` | UX — fde-triage/domain-guide/architect/designer 흐름으로 UI 설계·프로토타입 |
| `/gido:harness:verify` | 검증 — veritas 패턴으로 quality/security/spec/verify 게이트 수행 |
| `/gido:harness:review` | 리뷰 — ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰 |
| `/gido:harness:coord` | 조율 — triage/plan/build/ux/verify/review 라우팅 및 결과 수렴 |

---

## `fde` — 프로토타이핑

Frontend Design Engineering — UI 먼저 만들고 역으로 스펙 추출.

| 커맨드 | 설명 |
|--------|------|
| `/gido:fde:brainstorm` | 서비스 분류 + UX/UI 전략 설계 |
| `/gido:fde:generate` | Design Brief → HTML/CSS/JS 프로토타입 |
| `/gido:fde:verify` | BRIEF 준수·가이드 위반 검증 |
| `/gido:fde:list` | 프로토타입 목록 및 상태 |
| `/gido:fde:serve` | 로컬 프리뷰 서버 |
| `/gido:fde:export` | 프로토타입 ZIP 내보내기 |

---

## `sponte` — 자율 실험 루프

Ratio(가설) → Corpus(구현) → Veritas(판정) 자율 사이클.

| 커맨드 | 설명 |
|--------|------|
| `/gido:sponte:setup` | 실험 루프 인터랙티브 셋업 |
| `/gido:sponte:run` | 실험 사이클 시작 (KEEP/DISCARD/CRASH 판정) |
| `/gido:sponte:strategy` | 전략 사이클 수동 실행 (Contra→Radix→Astra) |
| `/gido:sponte:status` | 양 트랙(spec/code) 현재 상태 |
| `/gido:sponte:query` | mem.md 쿼리 (failures/confirmed/hypotheses) |
| `/gido:sponte:report` | 실험 히스토리 보고서 |
| `/gido:sponte:resume` | 세션 이어받기 (session.json 기반) |

---

## `muse` — 자기 개선 엔진

코드베이스 패턴 학습 → 스킬·규칙·훅 자동 생성.

| 커맨드 | 설명 |
|--------|------|
| `/gido:muse:init` | MUSE 메모리 디렉토리 초기화 |
| `/gido:muse:analyze` | 코드베이스 패턴 추출 (instinct) |
| `/gido:muse:suggest` | 패턴 기반 스킬·규칙·훅 제안 |
| `/gido:muse:suggestions` | 미처리 제안 목록 |
| `/gido:muse:list` | 메모리 파일 목록 |
| `/gido:muse:read` | 메모리 파일 읽기 |
| `/gido:muse:write` | 메모리 파일 작성·수정 |
| `/gido:muse:append` | 학습 엔트리 추가 |
| `/gido:muse:claude` | MUSE 학습 결과 → Claude 스킬 연동 |
| `/gido:muse:inject-context` | MUSE 학습 컨텍스트를 세션에 주입 |

---

## `copula` — 지식 그래프

지식 축적 엔진 (specs·decisions·rules·code·patterns·experiments·bugs·metrics·concepts 통합 그래프).

> **CLI 전용**: `gido copula <action>` 형식. Claude Code 플러그인 커맨드 없음.

| 커맨드 | 설명 |
|--------|------|
| `gido copula search <query>` | 지식 검색 (`--type` 필터, `-n` 한도) |
| `gido copula health` | 그래프 건강 점수 (orphan, missing connections) |
| `gido copula stats` | 노드/엣지 통계 |
| `gido copula index` | 인덱싱 실행 (소스에서 그래프 재구축) |
| `gido copula gaps` | 갭 분석 (orphan 노드, 누락 연결) |
| `gido copula analysis` | 그래프 분석 (god 노드, 의외 연결, lint) |
| `gido copula export` | 그래프 내보내기 (Obsidian/JSON/HTML) |
| `gido copula diff` | 스냅샷 간 변경 사항 |
| `gido copula explain <node>` | 노드 및 관련 지식 설명 |

---

## `hooks` — 이벤트 훅

GIDO 이벤트 훅 (pre-commit, post-build, pre-push 등) 관리.

| 커맨드 | 설명 |
|--------|------|
| `/gido:hooks:list` | 등록된 훅 목록 |
| `/gido:hooks:register <id>` | 훅 신규 등록 |
| `/gido:hooks:remove <id>` | 훅 삭제 |
| `/gido:hooks:run <id>` | 훅 수동 실행 |

---

## `util` — 유틸리티

스펙 검색·목록·내보내기 보조 명령.

| 커맨드 | 설명 |
|--------|------|
| `/gido:util:search <keyword>` | 스펙 키워드 전문 검색 |
| `/gido:util:list [target]` | 스펙·매핑·템플릿 목록 |
| `/gido:util:export <spec>` | 스펙을 Markdown/JSON으로 내보내기 |

---

## `quality` — 품질 리포트

| 커맨드 | 설명 |
|--------|------|
| `/gido:quality:report` | 프로젝트 전체 품질 종합 리포트 (Markdown/HTML) |

---

## `tools` — 도구 탐색

| 커맨드 | 설명 |
|--------|------|
| `/gido:tools:list` | GIDO 사용 가능 도구·스킬·에이전트 전체 목록 |

---

## 단독 스킬 (namespace 없음)

namespace에 속하지 않는 진입점·교차 영역 스킬. `gido:init`만 루트 스킬로 유지되며 나머지는 커맨드 파일만 존재.

| 커맨드 | 설명 |
|--------|------|
| `/gido` | GIDO 루트 인덱스 (전체 카탈로그) |
| `/gido:init` | 새 스펙/프로젝트 생성 진입점 |
| `/gido:brainstorm <topic>` | 브레인스토밍 — 아이디어 → 설계 문서 (모든 도메인 공통) |
| `/gido:help` | 도움말 |
| `/gido:harness <request>` | 자연어 요청 진입점 → [harness namespace](#harness--워크플로우-라우터) 자동 라우팅 |

---

## 마이그레이션 노트 (구 → 신)

**namespace로 이동된 항목**:
- `/gido:tdd` → `/gido:code:tdd`
- `/gido:debug` → `/gido:code:debug`
- `/gido:progress` → `/gido:project:progress`
- `/gido:red-flags` → `/gido:check:red-flags`

**루트 스킬 정리 (명령은 유지, AI 루트 스킬만 제거)**:
- `/gido:spec` → `spec` namespace 사용 (`/gido:spec:new` 등)
- `/gido:sponte` → `sponte` namespace 사용
- `/gido:fix` → `/gido:code:fix`
- `/gido:quality` → `/gido:check:quality` 또는 `/gido:quality:report`
- `/gido:verify` → `/gido:check:gate` 또는 `/gido:analyze:gap`
- `/gido:auto` / `/gido:flow` → `/gido:harness` (자연어 라우팅으로 통합)
- `/gido:index` / `/gido:guide` → 제거 (내용은 `/gido` 루트 인덱스로 통합)
