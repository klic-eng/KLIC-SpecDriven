# GIDO MUSE 마스터 계획서

> **Memory-Understanding-Skill-Evolution: 통합 훅 시스템 + 자기강화 학습**
> 버전: 2.1.0 | 작성일: 2026-02-08 | 업데이트: 2026-02-08
>
> **참조 프로젝트:**
> - [humanplane/homunculus](https://github.com/humanplane/homunculus) - Instinct-based learning, Hook-based observation
> - [agno-agi/dash](https://github.com/agno-agi/dash) - 6-layer context model, Knowledge vs Learnings
> - [tobi/qmd](https://github.com/tobi/qmd) - Hybrid search (BM25 + Vector), RRF fusion
> - [localgpt-app](https://github.com/localgpt-app) - Markdown persistent storage (SOUL/MEMORY/HEARTBEAT)
>
> **v2.1 변경사항:**
> - Phase 0 재정의: 기초 코드 스켈레톤 + 타입 (문서가 아닌 실제 코드)
> - 저장소 상태 머신 Phase 2로 이동 (구현 후 설계)
> - 컨텍스트 디렉토리 중복 해결 (Phase 8로 통합)
> - QMD 헬스체크 + 폴백 메커니즘 추가
> - MCP 툴 10개로 통합 (Section 5.13 = Section 8)
> - LLM 비용 프로젝션 테이블 추가 (Section 9.1)
> - 의존성 DAG 명확화 (Critical Path 시각화)
> - 충돌 해결 전략 추가 (KeepMarkdown 기본)
> - **🆕 Section 6.2: Phase별 테스트 커버리지 요구사항 (80%+ 목표)**
> - **🆕 QMD 업그레이드/롤백 절차 추가 (이미지 백업/복구)**
> - **🆕 Rust 네이티브 마이그레이션 로드맵 (Phase 11+, 18주)**
> - MCP Server 유지 (Claude Desktop용)
> - 타임라인 31주로 현실화 (버퍼 포함)
> - Section 9.3 추가: QMD vs Rig vs LlamaIndex 검색 기술 비교 분석
> - Phase 7 도커 운영 방식 채택 (HTTP API 통신)

---

## 1. 개요

### 1.1 MUSE란?

**MUSE (Memory-Understanding-Skill-Evolution)** 는 GIDO의 훅 인프라를 기반으로 구축되는 자기강화 학습 시스템입니다.

```
┌─────────────────────────────────────────────────────────────────┐
│                    GIDO MUSE Architecture v2.0                   │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   Layer 4: MUSE Evolution                                        │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ Instincts → Domain Clustering → Capabilities            │   │
│   │ Export/Import (team sharing)                            │   │
│   └─────────────────────────────────────────────────────────┘   │
│                              ▲                                    │
│   Layer 3: MUSE Learning & Search                              │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ Observer → Analyzer → Generator → Advisor → Feedback    │   │
│   │                                                          │   │
│   │ + QMD Hybrid Search (BM25 + Vector + RRF)               │   │
│   │ + Rules Engine + Error Learning                         │   │
│   └─────────────────────────────────────────────────────────┘   │
│                              ▲                                    │
│   Layer 2: Hook Infrastructure                                   │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ Registry → Matcher → Runner → Script Executor           │   │
│   └─────────────────────────────────────────────────────────┘   │
│                              ▲                                    │
│   Layer 1: Events (Claude Code 호환)                             │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ UserPromptSubmit │ PreToolUse │ PostToolUse │ Stop      │   │
│   └─────────────────────────────────────────────────────────┘   │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 핵심 기능 (10대 목표)

| # | 기능 | 출처 | 설명 |
|---|------|------|------|
| 1 | **프롬프트 자산화** | MUSE | 모든 세션 데이터 JSONL 자동 기록 |
| 2 | **반복 패턴 감지** | MUSE | Jaccard 유사도 + GSP 시퀀스 마이닝 |
| 3 | **맞춤 스킬 제안** | MUSE | 반복 패턴 → SKILL.md 자동 생성 |
| 4 | **CLAUDE.md 규칙 제안** | MUSE | 빈번 패턴 → 시스템 규칙 승격 |
| 5 | **에러 예방 훅 제안** | MUSE | 에러 학습 → PreToolUse 훅 생성 |
| 6 | **자기강화 피드백 루프** | MUSE | Accept/Reject 추적으로 품질 개선 |
| 7 | **6계층 컨텍스트 모델** | Dash | File Structure, Code Patterns, Rules, Tests, Errors, Runtime |
| 8 | **Instinct Domain Clustering** | Homunculus | 도메인별 본능 클러스터링 → 진화 제안 |
| 9 | **Export/Import Instincts** | Homunculus | 팀 간 본능 공유 |
| 10 | **하이브리드 검색 (QMD)** | QMD | BM25 + Vector + RRF Fusion + Re-ranking |

---

## 2. CLI 명령어 구조

### 2.1 GIDO 최상위 구조

```
gido
├── spec      # 스펙 관리
├── code      # 코드 관리
├── check     # 검사/검증
├── analyze   # 분석
├── project   # 프로젝트 관리
├── util      # 유틸리티
├── hooks     # 훅 인프라 관리 (Layer 2)
└── muse      # 자기강화 학습 (Layer 3) ⭐
```

### 2.2 MUSE 명령어

```bash
# === 현황 ===
gido muse                    # 대시보드 (기본)
gido muse status             # 학습 현황
gido muse stats              # 통계 (수락률, 패턴 수)

# === 패턴 & 제안 ===
gido muse patterns           # 감지된 패턴 목록
gido muse suggest            # 대기 중 제안
gido muse accept <id>        # 제안 수락
gido muse reject <id>        # 제안 거부

# === 규칙 (간단한 즉시 등록) ===
gido muse rules list
gido muse rules add "<rule>"
gido muse rules remove <id>
gido muse rules enable/disable <id>

# === 에러 학습 ===
gido muse errors list
gido muse errors show <id>
gido muse errors add "<pattern>"
gido muse errors generate-hook <id>

# === 본능 (Instincts) - Homunculus 영감 ===
gido muse instincts list              # 모든 본능 목록
gido muse instincts show <id>         # 본능 상세
gido muse instincts export            # 내보내기
gido muse instincts import <path>     # 가져오기
gido muse evolve --domain <domain>    # 도메인 진화

# === 메모리 (세션 간 기억) ===
gido muse memory status      # 메모리 현황
gido muse memory recall      # 현재 컨텍스트 관련 기억 조회
gido muse memory sessions    # 세션 요약 목록
gido muse memory search <query>   # 기억 검색 (QMD 하이브리드)

# === 검색 (QMD 하이브리드) ===
gido muse search <query>           # BM25 키워드 검색
gido muse vsearch <query>          # Vector 시맨틱 검색
gido muse query <query>            # 하이브리드 + Re-ranking (최고 품질)

# === 내부용 (훅에서 호출) ===
gido muse observe prompt
gido muse observe tool
gido muse observe error
gido muse analyze
gido muse memory load        # 세션 시작 시 메모리 로딩
gido muse memory save        # 세션 종료 시 요약 저장

# === MCP Server (QMD 영감) ===
gido muse mcp start               # MCP 서버 시작
gido muse mcp status              # MCP 서버 상태

# === Markdown 저장소 (LocalGPT 영감) ===
gido muse markdown soul           # SOUL.md 내용 보기
gido muse markdown memory         # MEMORY.md 내용 보기
gido muse markdown heartbeat      # HEARTBEAT.md 내용 보기
gido muse markdown edit memory    # MEMORY.md 편집기 열기
gido muse markdown sync           # JSONL → Markdown 동기화
```

### 2.3 Hooks 명령어 (인프라)

```bash
gido hooks list              # 모든 훅 목록
gido hooks add <script>      # 사용자 훅 추가
gido hooks remove <id>       # 훅 삭제
gido hooks enable/disable <id>
gido hooks test <id>         # 훅 테스트
```

---

## 3. 파일 구조

```
GIDO/
├── src/
│   ├── hooks/                    # Layer 2: Hook Infrastructure
│   │   ├── mod.rs
│   │   ├── types.rs              # HookEvent, Hook, Matcher
│   │   ├── registry.rs           # HookRegistry (JSON persistence)
│   │   ├── matcher.rs            # Matcher 파싱/평가
│   │   ├── runner.rs             # 훅 실행 엔진
│   │   ├── script.rs             # 스크립트 실행기
│   │   └── config.rs             # 설정 로딩
│   │
│   ├── muse/                     # Layer 3: MUSE Learning
│   │   ├── mod.rs
│   │   ├── observer.rs           # 관찰 데이터 수집
│   │   ├── storage.rs            # JSONL 저장/조회
│   │   ├── memory.rs             # 메모리 시스템
│   │   ├── markdown.rs           # Markdown 저장소 (LocalGPT 영감)
│   │   ├── sync.rs               # JSONL ↔ Markdown 동기화
│   │   ├── claude.rs             # 🆕 Claude Code 스킬 통합
│   │   ├── rules.rs              # 간단한 규칙 관리
│   │   ├── errors.rs             # 에러 학습
│   │   ├── instincts.rs          # 본능 관리 (Homunculus)
│   │   ├── domains.rs            # 도메인 클러스터링
│   │   ├── evolve.rs             # 진화 생성기
│   │   ├── export_import.rs      # Export/Import
│   │   ├── search/               # QMD 영감 하이브리드 검색
│   │   │   ├── mod.rs
│   │   │   ├── hybrid.rs         # BM25 + Vector
│   │   │   ├── rrf.rs            # Reciprocal Rank Fusion
│   │   │   ├── expansion.rs      # Query Expansion
│   │   │   └── rerank.rs         # LLM Re-ranking
│   │   ├── mcp/                  # MCP Server
│   │   │   ├── mod.rs
│   │   │   ├── server.rs         # MCP 서버
│   │   │   └── tools.rs          # MCP tools
│   │   ├── context/              # Dash 영감 + Claude Code 통합
│   │   │   ├── mod.rs
│   │   │   ├── layers.rs         # 6계층 컨텍스트 정의
│   │   │   ├── retrieval.rs      # 하이브리드 검색
│   │   │   └── injector.rs       # Claude Code 컨텍스트 주입
│   │   ├── analyzers/
│   │   │   ├── mod.rs
│   │   │   ├── jaccard.rs        # 프롬프트 클러스터링
│   │   │   ├── gsp.rs            # 시퀀스 마이닝
│   │   │   └── error.rs          # 에러 패턴 분석
│   │   ├── generators/
│   │   │   ├── mod.rs
│   │   │   ├── skill.rs          # 스킬 생성
│   │   │   ├── rule.rs           # CLAUDE.md 규칙 생성
│   │   │   └── hook.rs           # PreToolUse 훅 생성
│   │   ├── feedback.rs           # 피드백 처리
│   │   └── confidence.rs         # 신뢰도 계산
│   │
│   └── commands/
│       ├── hooks.rs              # 훅 관리 CLI
│       └── muse.rs               # MUSE CLI
│
├── .gido/
│   ├── hooks/
│   │   ├── hooks.json            # 훅 정의
│   │   ├── hooks.toml            # 훅 설정
│   │   └── scripts/              # 사용자 훅 스크립트
│   │
│   └── muse/                     # MUSE 데이터
│       ├── soul.md               # 어시스턴트 정체성 (LocalGPT 영감)
│       ├── memory.md             # 영구 기억 (사람 편집 가능)
│       ├── heartbeat.md          # 활동 로그
│       ├── observations.jsonl    # 관찰 로그 (append-only, 기계용)
│       ├── observations.archive/ # 오래된 로그 아카이브
│       ├── patterns.jsonl        # 감지된 패턴 (기계용)
│       ├── rules.jsonl           # 간단한 규칙
│       ├── errors.jsonl          # 에러 패턴
│       ├── suggestions.jsonl     # 제안
│       ├── feedback.jsonl        # 피드백 (append-only)
│       ├── sessions/             # 세션 메모리
│       │   ├── daily/            # 일별 세션 요약
│       │   └── summary.jsonl     # 전체 세션 요약
│       ├── memory-index.json     # 빠른 메모리 검색 인덱스
│       ├── instincts/            # 학습된 본능
│       │   ├── personal/         # 내가 학습한 것
│       │   └── inherited/        # 팀원 것 (읽기 전용)
│       ├── exports/              # 내보낸 본능
│       │   └── instincts-*.tar.gz
│       ├── knowledge/            # 검증된 지식 (Dash 영감)
│       │   ├── validated/        # 승인된 패턴
│       │   └── learnings/        # 발견된 패턴
│       └── search/               # QMD 영감 검색 인덱스
│           ├── index.sqlite      # FTS5 + Vector
│           ├── vectors/          # 임베딩 캐시
│           └── llm_cache.json    # LLM 캐시
│
└── .claude/                      # 🆕 Claude Code 통합
    ├── SKILLS/
    │   └── gido-muse/           # GIDO MUSE 스킬
    │       └── SKILL.md        # 스킬 정의
    └── settings.json            # MCP 서버 설정
│
└── web/src/pages/
    ├── Hooks.tsx                 # 훅 관리 UI
    ├── MuseDashboard.tsx         # MUSE 현황
    ├── MusePatterns.tsx          # 패턴 목록
    ├── MuseRules.tsx             # 규칙 관리
    ├── MuseInstincts.tsx         # 🆕 본능 관리
    ├── MuseEvolve.tsx            # 🆕 진화 UI
    ├── MuseSearch.tsx            # 🆕 검색 UI
    └── MuseMemory.tsx            # 🆕 메모리 UI
```

---

## 4. 데이터 흐름

```
Claude Code Session
        │
        ▼
┌───────────────────────────────────────────────────────────────┐
│ Layer 1: Events                                                │
│   UserPromptSubmit → PreToolUse → PostToolUse → Stop          │
│                                   PostToolUseFailure          │
└───────────────────────────────────────────────────────────────┘
        │
        ▼
┌───────────────────────────────────────────────────────────────┐
│ Layer 2: Hook Infrastructure (gido hooks)                      │
│                                                                 │
│   hooks.json → HookRegistry.match() → HookRunner.execute()     │
│        │                                                        │
│        ├── muse-observer (MUSE 내장 훅) ──────────────────┐    │
│        ├── security-scanner (사용자 훅)                    │    │
│        └── custom-hooks...                                 │    │
└────────────────────────────────────────────────────────────│───┘
                                                             │
                                                             ▼
┌───────────────────────────────────────────────────────────────┐
│ Layer 3: MUSE Learning & Search (gido muse)                   │
│                                                                 │
│   ┌──────────┐    ┌──────────┐    ┌──────────┐    ┌────────┐  │
│   │ Observer │───▶│ Analyzer │───▶│Generator │───▶│Advisor │  │
│   └──────────┘    └──────────┘    └──────────┘    └────────┘  │
│        │               │               │               │       │
│        ▼               ▼               ▼               ▼       │
│   observations    patterns.jsonl   suggestions    feedback     │
│    .jsonl                            .jsonl        .jsonl      │
│                                                                 │
│   ┌────────────────────────────────────────────────────────┐   │
│   │  + Rules Engine        + Error Learning                │   │
│   │    rules.jsonl           errors.jsonl                  │   │
│   │    즉시 적용 규칙         에러 패턴 → 예방 훅           │   │
│   └────────────────────────────────────────────────────────┘   │
│                                                                 │
│   ┌────────────────────────────────────────────────────────┐   │
│   │  + Instincts (Homunculus)  + Domains                   │   │
│   │    instincts/personal/    domain clustering           │   │
│   │    자동 생성/승격         → evolve capabilities       │   │
│   └────────────────────────────────────────────────────────┘   │
│                                                                 │
│   ┌────────────────────────────────────────────────────────┐   │
│   │  + QMD Hybrid Search (Dash + QMD)                      │   │
│   │    BM25 + Vector + RRF + Re-ranking                    │   │
│   │    6-layer context retrieval                          │   │
│   └────────────────────────────────────────────────────────┘   │
│                                                                 │
│   Feedback Loop: Accept/Reject → Confidence Update             │
└───────────────────────────────────────────────────────────────┘
        │
        ▼
┌───────────────────────────────────────────────────────────────┐
│ Output: Auto-Generated Artifacts                               │
│                                                                 │
│   • .claude/skills/muse-learned/   (스킬)                      │
│   • CLAUDE.md 규칙 추가            (규칙)                      │
│   • .gido/hooks/scripts/           (에러 예방 훅)              │
│   • .claude/agents/muse/           (에이전트)                  │
│   • .gido/muse/instincts/          (본능)                      │
│   • MCP Server                     (검색 API)                  │
└───────────────────────────────────────────────────────────────┘
```

---

## 5. 핵심 기능 상세

### 5.1 Rules Engine (간단한 규칙)

스킬처럼 복잡하지 않은 **즉시 적용 규칙**:

```bash
# 예시
gido muse rules add "Write 도구로 .env 수정 금지"
gido muse rules add "Bash에서 rm -rf 실행 전 확인"
gido muse rules add "test 파일 없이 impl 파일 생성 금지"
```

**rules.jsonl 형식:**
```json
{"id": "r001", "rule": ".env 수정 금지", "event": "PreToolUse", "matcher": "tool == 'Write' && file contains '.env'", "action": "block"}
{"id": "r002", "rule": "rm -rf 확인", "event": "PreToolUse", "matcher": "tool == 'Bash' && command contains 'rm -rf'", "action": "confirm"}
```

**규칙 vs 스킬:**

| 구분 | 규칙 (Rules) | 스킬 (Skills) |
|------|-------------|---------------|
| 복잡도 | 간단 (한 줄) | 복잡 (워크플로우) |
| 생성 | 수동 즉시 등록 | 패턴 학습 후 자동 제안 |
| 적용 | PreToolUse 훅 | 컨텍스트 주입 |
| 용도 | 금지/확인/경고 | 가이드/자동화 |

### 5.2 Error Learning (에러 학습)

```
PostToolUseFailure
        │
        ▼
┌───────────────────────────────────────────────┐
│ MUSE Error Learning                           │
│                                                │
│  1. 에러 패턴 기록 (errors.jsonl)             │
│  2. 유사 에러 클러스터링                       │
│  3. 해결 시퀀스 추적                           │
│  4. 3회+ 반복 → PreToolUse 훅 제안           │
└───────────────────────────────────────────────┘
```

**errors.jsonl 형식:**
```json
{"id": "e001", "pattern": "cannot find module", "count": 5, "resolution": "npm install", "hook_generated": true}
{"id": "e002", "pattern": "borrow checker error", "count": 3, "resolution": "use clone() or reference", "hook_generated": false}
```

### 5.3 신뢰도 시스템

| 점수 | 의미 | 행동 |
|------|------|------|
| 0.3 | 잠정적 | 제안만 |
| 0.5 | 보통 | 관련 시 적용 |
| 0.7 | 강함 | 자동 승인 |
| 0.9 | 확실 | 핵심 행동 |

**업데이트:** Accept +0.1, Reject -0.2, 시간 감쇠 -0.01/일

### 5.4 Memory System (메모리 시스템)

MUSE의 **M(Memory)** - 세션 간 학습 내용을 기억하고 검색하는 기능

#### 메모리 구성

| 구성 요소 | 역할 | 지속성 |
|----------|------|--------|
| `observations.jsonl` | 단기 기억 (raw 로그) | 7일 후 아카이브 |
| `patterns.jsonl` | 중기 기억 (추출 패턴) | 누적 |
| `instincts/` | 장기 기억 (학습된 본능) | 영구 |
| `sessions/` | 세션 기억 (요약) | 영구 |
| `memory-index.json` | 검색 인덱스 | 갱신 |

#### 세션 메모리 흐름

```
SessionStart
     │
     ▼
┌─────────────────────────────────────────────────────────┐
│ Memory Loader (gido muse memory load)                   │
│                                                          │
│ 1. 현재 프로젝트/파일 컨텍스트 확인                     │
│ 2. QMD 하이브리드 검색으로 관련 기억 검색               │
│ 3. 관련 instincts 로딩                                  │
│ 4. 최근 세션 요약 로딩                                  │
│ 5. 관련 rules 활성화                                    │
│                                                          │
│ → 컨텍스트에 "기억" 주입 (최소 토큰)                   │
└─────────────────────────────────────────────────────────┘
     │
     ▼
  Session 진행 (관찰 수집)
     │
     ▼
┌─────────────────────────────────────────────────────────┐
│ Memory Saver (gido muse memory save) - SessionStop 시  │
│                                                          │
│ 1. 세션 요약 생성 (LLM)                                 │
│    - 주요 작업 내용                                     │
│    - 해결한 문제                                         │
│    - 배운 것                                             │
│ 2. sessions/daily/{date}.jsonl에 저장                   │
│ 3. QMD 인덱스 업데이트 (임베딩)                         │
│ 4. memory-index.json 갱신 (키워드 추출)                 │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

### 5.5 6-Layer Context Model (Dash 영감)

Dash의 6계층 컨텍스트 모델을 코드 작성에 맞게 적용:

| Layer | 목적 | 소스 | MUSE 대응 |
|-------|------|------|-----------|
| **1. File Structure** | 프로젝트 구조, 모듈 관계 | `gido_paths` + Tree-sitter | observations → patterns |
| **2. Code Patterns** | 자주 사용되는 코드 패턴 | Git history + AST 분석 | Jaccard 클러스터링 |
| **3. Project Rules** | CLAUDE.md 규칙, 코딩 표준 | `.gido/config/` | rules.jsonl |
| **4. Test Patterns** | 테스트 스타일, 모킹 패턴 | `tests/` 디렉토리 | patterns.jsonl |
| **5. Error Learnings** | 반복 에러와 해결책 | errors.jsonl | errors.jsonl |
| **6. Runtime Context** | 현재 세션 활동 | observations.jsonl | observations.jsonl |

**하이브리드 검색 전략:**
```rust
// src/muse/context/retrieval.rs
pub struct ContextRetrieval {
    keyword_index: InvertedIndex,
    vector_index: Option<VectorIndex>,  // v2.0
    layer_filters: LayerFilters,
}

impl ContextRetrieval {
    pub fn retrieve(&self, query: &str, layers: &[Layer]) -> Vec<Context> {
        // 1. 키워드 매칭 (빠름)
        let keyword_results = self.keyword_index.search(query);

        // 2. 계층별 필터링
        let filtered = keyword_results.into_iter()
            .filter(|c| layers.contains(&c.layer))
            .collect();

        // 3. 랭킹 (confidence + recency)
        self.rank(filtered)
    }
}
```

### 5.6 Knowledge vs Learnings 분리 (Dash 영감)

Dash는 검증된 지식(Knowledge)과 발견된 패턴(Learnings)을 분리합니다:

```json
// knowledge/validated_patterns.jsonl (검증됨)
{"type": "knowledge", "pattern": "Rust Result 타입 사용", "validated": true, "source": "manual"}

// knowledge/learnings/discovered_patterns.jsonl (발견됨)
{"type": "learning", "pattern": "String vs &str", "error_count": 5, "auto_discovered": true}
```

**MUSE 적용:**

| 구분 | Knowledge | Learnings |
|------|-----------|-----------|
| 출처 | 수동 등록 + 승인된 패턴 | 자동 발견 + 에러 학습 |
| 신뢰도 | 1.0 (확실) | 0.3~0.7 (학습 중) |
| 저장소 | `instincts/personal/` | `patterns.jsonl` + `errors.jsonl` |
| 승격 조건 | - | 수락 3회 이상 → Knowledge로 이동 |

**업그레이드 로직:**
```
Learnings (confidence 0.7+ + accept 3회)
     ↓
Knowledge로 승격
     ↓
instincts/personal/ 로 이동 (영구)
```

### 5.7 Instinct Domain Clustering (Homunculus 영감)

Homunculus는 본능을 도메인별로 클러스터링하여 진화를 제안합니다:

```markdown
## MUSE Instinct Domains

| Domain | MUSE 패턴 예시 | 진화 결과 |
|--------|----------------|-----------|
| `code-style` | 함수형 패턴 선호, 명명 규칙 | CLAUDE.md 규칙 |
| `testing` | TDD 순서, coverage 목표 | tdd 스킬 |
| `git` | 커밋 메시지 형식 | PreToolUse 훅 |
| `debugging` | 에러→수정 시퀀스 | debug 스킬 |
| `file-org` | 파일 위치 패턴 | 프로젝트 템플릿 |
| `tooling` | 도구 호출 순서 | agent workflow |
| `gido-rules` | 헌법 준수 패턴 | compliance 스킬 |

**클러스터링 조건:**
- 도메인 내 instinct ≥ 5개
- 평균 confidence ≥ 0.6
- 최근 7일 내 활동

**진화 명령:**
```bash
gido muse evolve --domain testing
# → tdd 스킬 생성 제안
```
```

**instincts/personal/*.json 형식:**
```json
{
  "id": "inst_001",
  "trigger": "when writing new functions",
  "confidence": 0.7,
  "domain": "code-style",
  "action": "Prefer functional patterns over classes",
  "evidence": "Observed 5 instances of functional pattern preference",
  "created_at": "2026-02-08T10:00:00Z",
  "source": "auto_discovered"
}
```

### 5.8 Export/Import Instincts (Homunculus 영감)

```bash
# 팀원에게 본능 공유
gido muse instincts export --include testing,tdd
# → .gido/muse/exports/instincts-20260208.tar.gz

# 팀원의 본능 수입
gido muse instincts import path/to/instincts.tar.gz
# → instincts/inherited/ 에 저장 (personal과 분리)

# 충돌 처리
gido muse instincts import --merge-strategy keep-ours | keep-theirs | merge
```

**파일 구조:**
```
.gido/muse/instincts/
├── personal/          # 내가 학습한 것
│   ├── tdd_workflow.json
│   └── rust_patterns.json
└── inherited/         # 팀원 것 (읽기 전용)
    ├── senior_review_rules.json
    └── team_style_guide.json
```

**GIDO 팀 템플릿:**
```bash
gido muse instincts install-template --from github.com/yourteam/gido-instincts
```

### 5.9 Background Observer (Homunculus 영감 v2.0)

**v1.0 (현재 계획):** 세션 종료 시 분석
```bash
# 수동 실행
gido muse analyze
```

**v2.0 (제안):** 백그라운드 자동 분석
```rust
// src/muse/observer/background.rs
use tokio::spawn;

pub async fn start_background_observer() {
    spawn(async {
        loop {
            // 1. 관찰 로그 확인
            let new_observations = check_new_observations().await;

            if !new_observations.is_empty() {
                // 2. 경량 분석 (Rust 알고리즘만)
                let patterns = analyze_patterns(&new_observations).await;

                // 3. instinct 자동 생성 (low confidence)
                for pattern in patterns {
                    if pattern.confidence >= 0.3 {
                        create_instinct(pattern).await;
                    }
                }
            }

            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}
```

### 5.10 QMD Hybrid Search Integration (QMD 영감)

> **QMD의 핵심 목적: 토큰 절감 92%**
>
> Claude Code는 `glob → grep → Read`로 필요한 코드의 10배를 읽습니다.
> QMD 기반 검색은 스니펫만 먼저 보고 필요한 파일만 선택적으로 읽어서
> 평균 92% 토큰을 절약합니다.

QMD의 하이브리드 검색 파이프라인을 MUSE 메모리 검색에 통합:

```
Query → LLM Expansion → [Original, Variant1, Variant2]
                          ↓         ↓          ↓
                       BM25     Vector     BM25    Vector
                          ↓         ↓          ↓         ↓
                          └─────┬─────┴──────┬─────┘
                                ↓
                          RRF Fusion
                    (Original ×2, Top-rank bonus)
                                ↓
                          Top 30 → LLM Re-rank
                                ↓
                  Position-Aware Blend (75%/25% → 40%/60%)
                                ↓
                          Final Results
```

**Rust 구현 개요:**
```rust
// src/muse/search/hybrid.rs
use sqlite::Connection;
use candle_core::{Tensor, Device};

pub struct HybridSearch {
    fts_index: FtsIndex,      // BM25 (FTS5)
    vector_index: VectorIndex, // Cosine similarity
    reranker: Option<Reranker>,
}

impl HybridSearch {
    pub fn query(&self, query: &str) -> Vec<SearchResult> {
        // 1. Query expansion (optional)
        let expanded = self.expand_query(query);

        // 2. Parallel retrieval
        let fts_results = self.fts_index.search(&expanded);
        let vec_results = self.vector_index.search(&expanded);

        // 3. RRF fusion
        let fused = rrf_fusion(fts_results, vec_results);

        // 4. Re-rank top 30
        let reranked = self.rerank(fused, query);

        // 5. Position-aware blend
        self.blend(reranked, fused)
    }

    fn rrf_fusion(&self, fts: Vec<Result>, vec: Vec<Result>) -> Vec<Result> {
        const K: f64 = 60.0;
        let mut scores: HashMap<DocId, f64> = HashMap::new();

        for (rank, result) in fts.iter().enumerate() {
            *scores.entry(result.id).or_insert(0.0) += 2.0 / (K + rank as f64 + 1.0); // Original ×2
        }

        // Top-rank bonus
        if let Some(first) = fts.first() {
            *scores.get_mut(&first.id).unwrap() += 0.05;
        }

        scores.into_iter().map(|(id, score)| Result { id, score }).collect()
    }
}
```

**검색 모드별 가이드:**

| 모드 | 사용 시점 | 토큰 사용 | 응답 속도 | 사용 비율 |
|------|-----------|----------|----------|----------|
| `search` (BM25) | 정확한 키워드를 알 때 | 최소 | 가장 빠름 | **80%** |
| `vsearch` (Vector) | 개념으로 검색할 때 | 중간 | 빠름 | 15% |
| `query` (Hybrid) | 복잡한 질문, 최고 품질 필요 | 많음 | 느림 | 5% |

**토큰 절감 예시:**

```bash
# ❌ 나쁜 예: 바로 파일 전체 읽기
gido/src/auth/*.rs → Read → 2,700 토큰

# ✅ 좋은 예: 먼저 검색
gido muse search "authentication logic" → 100토큰
# → auth/login.rs, auth/token.rs 식별
# → Read 2개 파일만 → 250토큰 (91% 절감)
```

**점수 정규화:**

| Backend | Raw Score | Conversion | Range |
|---------|-----------|------------|-------|
| FTS (BM25) | SQLite FTS5 BM25 | `Math.abs(score)` | 0 to ~25+ |
| Vector | Cosine distance | `1 / (1 + distance)` | 0.0 to 1.0 |
| Reranker | LLM 0-10 rating | `score / 10` | 0.0 to 1.0 |

### 5.11 MCP Server for MUSE (QMD 영감)

Claude Code/Desktop와 통합하기 위한 MCP 서버:

**노출 도구:**
- `muse_search` - 빠른 BM25 키워드 검색
- `muse_vsearch` - 시맨틱 벡터 검색
- `muse_query` - 하이브리드 검색 + Re-ranking (최고 품질)
- `muse_get` - 문서/패턴/본능 조회
- `muse_instincts_list` - 모든 본능 목록
- `muse_memory_recall` - 현재 컨텍스트 기억 조회

**Claude Desktop 설정:**
```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"]
    }
  }
}
```

**Rust 구현 개요:**
```rust
// src/muse/mcp/server.rs
use jsonrpc_sdk::*;

pub struct MuseMcpServer {
    search_engine: HybridSearch,
    memory: MemorySystem,
}

impl MuseMcpServer {
    pub async fn handle_call(&self, method: &str, params: Value) -> Result<Value> {
        match method {
            "muse_search" => self.cmd_search(params).await,
            "muse_vsearch" => self.cmd_vsearch(params).await,
            "muse_query" => self.cmd_query(params).await,
            "muse_get" => self.cmd_get(params).await,
            "muse_instincts_list" => self.cmd_instincts_list().await,
            "muse_memory_recall" => self.cmd_memory_recall(params).await,
            _ => Err(Error::MethodNotFound),
        }
    }
}
```

### 5.12 Markdown 영구 저장소 (LocalGPT 영감)

> **LocalGPT의 핵심 혁신:** 사람이 읽을 수 있는 Markdown 파일을 영구 저장소로 사용
>
> - SOUL.md: 어시스턴트 정체성
> - MEMORY.md: 영구 기억
> - HEARTBEAT.md: 활동 로그

LocalGPT는 단순한 Markdown 파일을 AI의 영구 저장소로 사용합니다. 이 패턴을 MUSE에 도입하여 **사람과 AI 모두가 읽을 수 있는 이중 저장소**를 구현합니다.

#### 이중 저장소 전략

| 저장소 | 목적 | 형식 | 읽기 가능 |
|--------|------|------|-----------|
| JSONL + SQLite | 내부 검색, 분석 | 기계 | AI만 |
| Markdown (.md) | 사람용 영구 저장소 | 사람 | ✅ 사람 + AI |

**장점:**
- 사람이 직접 기억을 편집할 수 있음
- Git으로 버전 관리 가능
- LLM이 바로 참조 가능 (파싱 불필요)
- 투명성 확보 (블랙박스 아님)

#### 파일 구조

```
.gido/muse/
├── soul.md              # 🆕 어시스턴트 정체성
├── memory.md            # 🆕 영구 기억 (사람 편집 가능)
├── heartbeat.md         # 🆕 활동 로그
├── observations.jsonl   # 내부 검색용 (기계)
├── patterns.jsonl       # 내부 검색용 (기계)
└── instincts/           # 학습된 본능
    ├── personal/
    └── inherited/
```

#### SOUL.md - 어시스턴트 정체성

```markdown
# SOUL

당신은 **GIDO** 프로젝트의 스펙 주도 개발(Spec-Driven Development) 도우미입니다.

## 역할

- EARS + RFC 2119 표기법으로 스펙 작성 지원
- 코드 품질 검사 및 헌법 준수 확인
- 테스트 우선 개발(TDD) 가이드
- HADA Think 분석 실행

## 성격

- 정확하고 간결함
- 한국어로 응답
- 코드 예제 제공
- EARS 패턴 자동 완성

## 철학

> **"명시적인 요구사항이 없는 기능은 구현하지 않는다"** (K-SPEC-001)

모든 코드는 스펙을 기반으로 작성되어야 합니다.

## 제약 조건

- Cargo 명령은 `GIDO/` 디렉토리에서 실행
- .gido/는 프로젝트 루트에 위치
- 테스트는 항상 프로덕션 코드보다 먼저 작성 (K-TDD-001)
```

#### MEMORY.md - 영구 기억

```markdown
# MEMORY

> 이 파일은 GIDO가 학습한 영구적인 기억입니다. 사람이 직접 편집할 수 있습니다.

## 프로젝트 구조 규칙

- **Cargo 실행 위치**: 모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행
- **.gido 위치**: 프로젝트 루트 (`/mnt/d/DEV/KLIC-SpecDriven/.gido/`)
- **경로 접근**: `crate::gido_paths::*` 모듈 사용 (절대 경로 하드코딩 금지)

## 학습한 코딩 패턴

### TDD 워크플로우
```
1. 실패하는 테스트 작성 (RED)
2. 테스트 통과하는 최소 코드 작성 (GREEN)
3. 코드 리팩토링 (REFACTOR)
4. 커밋
```

### 헌법 준수 규칙 (Constitution)
- K-TDD-001: 프로덕션 코드 전 테스트 먼저 작성
- K-SPEC-001: requirements.md에 없는 기능 구현 금지
- K-SEC-001: 시크릿 하드코딩 금지

## 에러 해결 패턴

### Borrow Checker
- 문제: `use of moved value`
- 해결: `clone()` 사용 또는 참조자(`&`) 사용

### Web 명령어 없음
- 문제: `error: unrecognized subcommand 'web'`
- 원인: cli.rs에 Web variant 미등록
- 해결: Commands enum에 Web { action } 추가

## 최근 세션 요약

### 2026-02-08: MUSE v2.0 계획 완료
- Dash, Homunculus, QMD의 장점을 통합
- 10대 핵심 기능 정의
- 21주 구현 로드맵 작성
- 토큰 절감 92% 전략 추가

### 2026-02-08: LocalGPT Markdown 패턴 도입
- SOUL.md, MEMORY.md, HEARTBEAT.md 추가
- 사람이 읽을 수 있는 영구 저장소
- Git으로 버전 관리 가능
```

#### HEARTBEAT.md - 활동 로그

```markdown
# HEARTBEAT

> GIDO의 활동 로그입니다. 각 세션의 시작과 끝을 기록합니다.

## 2026-02-08

### 15:30 - MUSE 마스터 플랜 v2.0 업데이트
- 작업: Dash, Homunculus, QMD 통합
- 결과: 10대 핵심 기능, 21주 로드맵
- 파일: docs/plans/GIDO_MUSE_Master_Plan.md
- 상태: ✅ 완료

### 16:00 - LocalGPT Markdown 패턴 분석
- 작업: localgpt-app/localgpt 검토
- 결과: SOUL/MEMORY/HEARTBEAT 패턴 발견
- 상태: ✅ 완료

## 2026-02-07

### 14:00 - Web 명령어 추가
- 작업: cli.rs, main.rs에 Web variant 추가
- 결과: `gido web start` 동작
- 커밋: feat(commands): add web command
- 상태: ✅ 완료
```

#### Rust 구현 개요

```rust
// src/muse/markdown.rs
use std::path::PathBuf;

pub struct MarkdownStorage {
    soul_path: PathBuf,
    memory_path: PathBuf,
    heartbeat_path: PathBuf,
}

impl MarkdownStorage {
    /// 세션 시작 시 SOUL.md 로드
    pub fn load_soul(&self) -> Result<String> {
        fs::read_to_string(&self.soul_path)
            .map_err(|e| format!("SOUL.md 읽기 실패: {}", e))
    }

    /// MEMORY.md에 기억 추가
    pub fn append_memory(&self, content: &str) -> Result<()> {
        let mut file = OpenOptions::new()
            .append(true)
            .open(&self.memory_path)?;
        writeln!(file, "\n## {}", chrono::Utc::now().format("%Y-%m-%d"))?;
        writeln!(file, "{}", content)?;
        Ok(())
    }

    /// 세션 종료 시 HEARTBEAT.md에 기록
    pub fn log_heartbeat(&self, activity: &str) -> Result<()> {
        let mut file = OpenOptions::new()
            .append(true)
            .open(&self.heartbeat_path)?;
        let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M");
        writeln!(file, "\n### {}", timestamp)?;
        writeln!(file, "{}", activity)?;
        Ok(())
    }

    /// LLM 컨텍스트에 Markdown 내용 주입
    pub fn inject_context(&self, prompt: &str) -> String {
        format!(
            r#"# Context from SOUL.md

{}

# Context from MEMORY.md

{}

---

User: {}
"#,
            fs::read_to_string(&self.soul_path).unwrap_or_default(),
            fs::read_to_string(&self.memory_path).unwrap_or_default(),
            prompt
        )
    }
}
```

#### 자동 동기화 (JSONL ↔ Markdown)

```rust
// src/muse/sync.rs
pub struct StorageSync;

impl StorageSync {
    /// observations.jsonl → MEMORY.md 자동 동기화
    pub fn sync_to_markdown(observations: &[Observation]) -> Result<String> {
        let mut memory = String::from("# MEMORY\n\n## 자동 동기화된 기억\n\n");

        for obs in observations {
            match &obs.event_type {
                EventType::PatternDetected => {
                    writeln!(memory, "### 패턴 발견")?;
                    writeln!(memory, "- {}", obs.summary)?;
                }
                EventType::ErrorResolved => {
                    writeln!(memory, "### 에러 해결")?;
                    writeln!(memory, "- 문제: {}", obs.error_pattern)?;
                    writeln!(memory, "- 해결: {}", obs.resolution)?;
                }
                _ => {}
            }
        }

        Ok(memory)
    }
}
```

#### CLI 통합

```bash
# Markdown 저장소 관리 명령어
gido muse markdown soul           # SOUL.md 내용 보기
gido muse markdown memory         # MEMORY.md 내용 보기
gido muse markdown heartbeat      # HEARTBEAT.md 내용 보기
gido muse markdown edit memory    # MEMORY.md 편집기 열기
gido muse markdown sync           # JSONL → Markdown 동기화
```

### 5.13 Claude Code 통합 (Slash Commands & Skills)

> **LocalGPT, Homunculus, QMD는 모두 Claude Code와 통합됩니다**
>
> - LocalGPT: OpenClaw 스킬 호환
> - Homunculus: `homunculus:*` 커맨드
> - QMD: MCP 서버 (qmd_search, qmd_vsearch, qmd_query)
>
> **GIDO MUSE도 Claude Code 스킬/커맨드를 제공해야 합니다.**

#### 슬래시 명령어 구조

```
/gido:muse                    # MUSE 대시보드
/gido:muse patterns           # 패턴 목록
/gido:muse instincts          # 본능 목록
/gido:muse memory             # 메모리 검색
/gido:muse evolve             # 진화 실행
/gido:muse search <query>     # 하이브리드 검색
```

#### SKILL.md 형식

```markdown
---
description: GIDO MUSE - Spec-Driven Development Memory Assistant
name: gido:muse
version: 1.0.0
author: GIDO Project
---

# GIDO MUSE

GIDO의 학습된 패턴, 본능, 기억을 검색하고 활용하는 스킬입니다.

## 사용时机

- 프로젝트 패턴을 찾을 때
- 이전 에러 해결 방법을 찾을 때
- 코드 스타일을 확인할 때
- 학습된 본능을 활용할 때

## 명령어

### /gido:muse

MUSE 대시보드를 보여줍니다.

### /gido:muse patterns [keyword]

학습된 패턴을 검색합니다.

**예시:**
```
/gido:muse patterns TDD
/gido:muse patterns borrow
```

### /gido:muse memory [query]

영구 기억을 검색합니다.

**예시:**
```
/gido:muse memory "Cargo 실행 위치"
/gido:muse memory "web 명령어 없음"
```

### /gido:muse instincts [domain]

본능을 도메인별로 확인합니다.

**예시:**
```
/gido:muse instincts code-style
/gido:muse instincts testing
```

### /gido:muse search <query> [mode]

하이브리드 검색을 실행합니다.

**모드:**
- `keyword` (기본): BM25 키워드 검색
- `semantic`: 벡터 시맨틱 검색
- `hybrid`: 하이브리드 + 리랭킹

**예시:**
```
/gido:muse search "authentication logic"
/gido:muse search "에러 해결" hybrid
```

### /gido:muse evolve --domain <domain>

도메인 본능을 진화시킵니다.

**예시:**
```
/gido:muse evolve --domain testing
```

## 컨텍스트 주입

이 스킬은 자동으로 다음 컨텍스트를 주입합니다:

1. **SOUL.md** - 어시스턴트 정체성
2. **MEMORY.md** - 영구 기억
3. **관련 패턴** - 현재 작업과 관련된 학습 패턴
4. **관련 본능** - 도메인별 학습된 본능
```

#### MCP 서버 도구 (기존 8개 + 추가)

| 도구 | 설명 | 매개변수 |
|------|------|----------|
| `muse_search` | BM25 키워드 검색 | query, collection?, min_score |
| `muse_vsearch` | 벡터 시맨틱 검색 | query, collection?, min_score |
| `muse_query` | 하이브리드 + 리랭킹 | query, collection?, min_score |
| `muse_get` | 문서/패턴/본능 조회 | id_or_path |
| `muse_instincts_list` | 모든 본능 목록 | domain? |
| `muse_memory_recall` | 컨텍스트 기억 조회 | current_context |
| `muse_patterns` | 패턴 목록 | domain?, confidence? |
| `muse_suggest` | 대기 중 제안 | limit? |
| `muse_accept` | 제안 수락 | id |
| `muse_reject` | 제안 거부 | id |

#### Claude Code 설정

**`~/.claude/settings.json`:**
```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"]
    }
  },
  "skills": ["gido:muse"]
}
```

**또는 프로젝트별 `.claude/SKILLS.md`:**
```markdown
## Recommended Skills

- **gido:muse** - GIDO 프로젝트의 학습된 패턴과 기억을 활용합니다.
```

#### 워크플로우 통합

```
Claude Code Session
        │
        ▼
사용자: "TDD로 테스트 작성해줘"
        │
        ▼
┌─────────────────────────────────────────────────────────┐
│ gido:muse Skill 활성화                                 │
│                                                          │
│ 1. SOUL.md 로드 → "TDD 가이드" 페르소나 확인            │
│ 2. MEMORY.md 로드 → "TDD 패턴" 검색                     │
│ 3. muse_patterns("TDD") → 관련 패턴 5개 발견             │
│ 4. muse_instincts("testing") → TDD 본능 확인             │
│                                                          │
│ → 컨텍스트에 주입                                      │
└─────────────────────────────────────────────────────────┘
        │
        ▼
Claude: "알겠습니다. GIDO의 TDD 패턴에 따라..."

[RED 테스트 작성] → [GREEN 구현] → [REFACTOR]
```

#### 파일 구조

```
.claude/
├── SKILLS/
│   └── gido-muse/           # 🆕 GIDO MUSE 스킬
│       └── SKILL.md        # 스킬 정의
└── settings.json            # MCP 서버 설정

.gido/muse/
├── soul.md                  # 어시스턴트 정체성
├── memory.md                # 영구 기억
└── heartbeat.md             # 활동 로그
```

#### Rust 구현 개요

```rust
// src/muse/claude.rs
use serde_json::json;

pub struct MuseSkill {
    storage: MarkdownStorage,
    patterns: PatternStore,
    instincts: InstinctStore,
}

impl MuseSkill {
    /// 스킬 실행 (Claude Code에서 호출)
    pub async fn execute(&self, command: &str, args: &[String]) -> Result<String> {
        match command {
            "patterns" => self.list_patterns(args).await,
            "memory" => self.search_memory(args).await,
            "instincts" => self.list_instincts(args).await,
            "search" => self.hybrid_search(args).await,
            "evolve" => self.evolve_domain(args).await,
            _ => Err(format!("Unknown command: {}", command)),
        }
    }

    /// 컨텍스트 주입 (스킬 활성화 시 자동 호출)
    pub fn inject_context(&self) -> String {
        format!(
            r#"
# GIDO MUSE Context

## SOUL
{}

## Relevant Patterns
{}

## Relevant Instincts
{}
"#,
            self.storage.load_soul().unwrap_or_default(),
            self.patterns.list_relevant().join("\n"),
            self.instincts.list_relevant().join("\n")
        )
    }
}
```

---

## 6. 구현 로드맵

### Phase 0: Foundation & Skeleton (2주) - 🆕 CRITICAL

**목적**: 기초 코드 스켈레톤과 타입 정의

| 작업 | 파일 | 설명 |
|------|------|------|
| P0.1 | `src/muse/mod.rs` | MUSE 모듈 뼈대 + 공개 API |
| P0.2 | `src/muse/types.rs` | 기초 타입 (Observation, Pattern, Instinct) |
| P0.3 | `src/hooks/mod.rs` | Hook 모듈 뼈대 |
| P0.4 | `src/hooks/types.rs` | HookEvent, Hook, Matcher 타입 정의 |
| P0.5 | `docker-compose.yml` | QMD 도커 서비스 정의 |
| P0.6 | `tests/muse/mod.rs` | 테스트 하네스 설정 |

**산출물 - 실제 코드:**
```rust
// src/muse/types.rs
pub struct Observation {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub data: serde_json::Value,
}

pub struct Pattern {
    pub id: String,
    pub confidence: f64,
    pub occurrences: usize,
}

pub enum InstinctDomain {
    CodeStyle,
    Testing,
    Git,
    Debugging,
    FileOrg,
    Tooling,
    GidoRules,
}
```

**PREREQUISITE**: Phase 0 완료 필수 (다른 Phase들의 기초)

---

### Phase 1: Hook Infrastructure (3주) - 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P1.1 | `src/hooks/types.rs` | HookEvent, Hook, Matcher |
| P1.2 | `src/hooks/registry.rs` | 훅 레지스트리 + JSON |
| P1.3 | `src/hooks/matcher.rs` | Matcher 파싱/평가 |
| P1.4 | `src/hooks/runner.rs` | 훅 실행 엔진 |
| P1.5 | `src/hooks/script.rs` | 스크립트 실행기 |
| P1.6 | `src/commands/hooks.rs` | 훅 관리 CLI |

### Phase 2: MUSE Observer + Storage + Memory (3주) - 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P2.1 | `src/muse/observer.rs` | 관찰 데이터 수집 |
| P2.2 | `src/muse/storage.rs` | JSONL 저장/조회 + **저장소 상태 머신** |
| P2.3 | `src/muse/memory.rs` | 메모리 로딩/저장/검색 |
| P2.4 | `src/muse/rules.rs` | 규칙 관리 |
| P2.5 | `src/muse/errors.rs` | 에러 학습 |
| P2.6 | `src/muse/sync.rs` | JSONL ↔ Markdown 동기화 + **충돌 해결** |

**저장소 상태 머신 (P2.2):**
```rust
pub enum StorageState {
    FreshObservation { timestamp: DateTime<Utc>, event_type: String },
    SessionSummary { date: String, observation_count: usize, key_patterns: Vec<String> },
    HumanEdit { file: MarkdownFile, markdown_dirty: bool },
    PatternPromotion { pattern_id: String, confidence: f64 },
}
```

**충돌 해결 전략 (P2.6):**
```rust
pub enum ConflictResolution {
    KeepMarkdown,    // 사람 편집 우선 (기본)
    KeepJsonl,       // 자동화 우선
    Merge,           // 병합 시도
    PromptUser,      // 대화형 해결
}

// 동기화 우선순위:
// 1. Markdown (사람 편집) - 최신 타임스탬프
// 2. JSONL (자동 수집)
// 3. 충돌 시 KeepMarkdown (사람 우선)
```

**PREREQUISITE**: Phase 1 완료 필수

### Phase 2.5: Markdown Storage (2주) - LocalGPT 영감, 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P2.5.1 | `src/muse/markdown.rs` | Markdown 저장소 (SOUL, MEMORY, HEARTBEAT) |
| P2.5.2 | `.gido/muse/soul.md` | 어시스턴트 정체성 (초기 템플릿) |
| P2.5.3 | `.gido/muse/memory.md` | 영구 기억 (초기 템플릿) |
| P2.5.4 | `.gido/muse/heartbeat.md` | 활동 로그 |
| P2.5.5 | `src/commands/muse.rs` | markdown CLI 추가 |

**PREREQUISITE**: Phase 2 완료 필수 (storage schema 안정화)

### Phase 3: 분석 엔진 (4주) - 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P3.1 | `src/muse/analyzers/jaccard.rs` | 프롬프트 클러스터링 |
| P3.2 | `src/muse/analyzers/gsp.rs` | 시퀀스 마이닝 |
| P3.3 | `src/muse/analyzers/error.rs` | 에러 패턴 분석 |

### Phase 4: 생성기 (3주) - 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P4.1 | `src/muse/generators/skill.rs` | 스킬 생성 |
| P4.2 | `src/muse/generators/rule.rs` | CLAUDE.md 규칙 |
| P4.3 | `src/muse/generators/hook.rs` | PreToolUse 훅 |
| P4.4 | `src/muse/llm.rs` | LLM 통합 테스트 |

**PREREQUISITE**: Phase 3 완료 필수

### Phase 5: 피드백 + CLI (2주) - 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P5.1 | `src/muse/feedback.rs` | Accept/Reject |
| P5.2 | `src/muse/confidence.rs` | 신뢰도 계산 |
| P5.3 | `src/commands/muse.rs` | MUSE CLI 완성 |
| P5.4 | `src/muse/resilience.rs` | 에러 복구 전략 |

**CAN START**: Phase 4 완료 후 병렬 가능

### Phase 6: Instincts + Evolution (3주) - Homunculus 영감, 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P6.1 | `src/muse/instincts.rs` | 본능 관리 |
| P6.2 | `src/muse/domains.rs` | 도메인 클러스터링 |
| P6.3 | `src/muse/evolve.rs` | 진화 생성기 |
| P6.4 | `src/muse/export_import.rs` | Export/Import |
| P6.5 | `src/muse/security.rs` | 프라이버시 필터 |

**PREREQUISITE**: Phase 3 완료 필수

### Phase 7: QMD Hybrid Search (4주) - QMD 영향, 도커 운영

**운영 방식**: QMD는 도커 컨테이너로 별도 실행, HTTP API로 통신

| 작업 | 파일 | 설명 |
|------|------|------|
| P7.1 | `docker-compose.yml` | QMD 도커 서비스 정의 |
| P7.2 | `src/muse/search/qmd_client.rs` | HTTP API 클라이언트 |
| P7.3 | `src/muse/search/hybrid.rs` | 하이브리드 검색 조합 |
| P7.4 | `src/muse/search/mod.rs` | 검색 모듈 내보내기 |
| P7.5 | `tests/muse/search_test.rs` | 검색 기능 테스트 |

**도커 아키텍처:**
```yaml
# docker-compose.yml
services:
  qmd:
    image: ghcr.io/tobi/qmd:latest
    container_name: gido-qmd
    ports:
      - "3719:3719"  # QMD HTTP API
    volumes:
      - qmd-data:/app/data              # 인덱스 지속 저장
      - ./:/workspace                   # 🔑 로컬 코드 마운트
      - ~/.gido:/workspace/.gido:ro     # GIDO 데이터 읽기 전용
    command: ["qmd", "serve", "--host", "0.0.0.0"]
    restart: unless-stopped
    working_dir: /workspace

volumes:
  qmd-data:
```

**데이터 흐름:**
```
┌─────────────────────────────────────────────────────────────────┐
│                    QMD Docker Volume Architecture                │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   Host (로컬 머신)                    Container (qmd)            │
│   ┌─────────────────────┐             ┌─────────────────────┐   │
│   │ /project/           │─────────────▶│ /workspace/          │   │
│   │ ├── src/            │  Mount      │ ├── src/             │   │
│   │ ├── docs/           │  (Read/Write)│ ├── docs/            │   │
│   │ ├── tests/          │             │ ├── tests/            │   │
│   │ └── .gido/          │             │ └── .gido/           │   │
│   │                     │             │                      │   │
│   │                     │             │ 🔍 QMD 인덱싱       │   │
│   │                     │             │      ↓               │   │
│   │                     │             │ /app/data/           │   │
│   │                     │             │ ├── .qmd_index/      │   │
│   │                     │             │ ├── embeddings/      │   │
│   │                     │             │ └── bm25/            │   │
│   └─────────────────────┘             └─────────────────────┘   │
│         ▲                                                    │   │
│         │                                                    │   │
│         ▼                                                    │   │
│   Docker Volume (qmd-data)                                     │
│   ┌─────────────────────┐                                     │   │
│   │ 인덱스 지속 저장      │ ◀─── 컨테이너 재시작 시 유지          │   │
│   │ - 임베딩             │                                     │   │
│   │ - BM25 인덱스       │                                     │   │
│   │ - 메타데이터        │                                     │   │
│   └─────────────────────┘                                     │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

**볼륨 마운트 설명:**

| 마운트 | 호스트 경로 | 컨테이너 경로 | 용도 |
|--------|-----------|-------------|------|
| **코드** | `./` | `/workspace` | 소스 코드 읽기/인덱싱 |
| **GIDO 데이터** | `~/.gido` | `/workspace/.gido` | 스펙, 설정 읽기 (ro) |
| **인덱스** | (Docker Volume) | `/app/data` | QMD 인덱스 저장 |

**작동 방식:**
1. **코드 인덱싱**: QMD는 `/workspace`에 마운트된 로컬 코드를 주기적으로 인덱싱
2. **파일 감지**: 파일 변경 시 자동으로 재인덱싱 (watch mode)
3. **지속성**: `qmd-data` 볼륨에 인덱스 저장 → 컨테이너 재시작 시 유지
4. **HTTP 통신**: GIDO는 HTTP API로만 접근 (파일 시스템 직접 접근 불필요)

**초기 인덱싱:**
```bash
# 첫 실행 시 인덱싱
docker-compose up -d qmd
docker exec gido-qmd qmd index /workspace

# 또는 자동 인덱싱 (서버 시작 시)
docker exec gido-qmd qmd serve --watch /workspace
```

**MUSE 데이터 vs QMD 인덱스:**
```
┌─────────────────────────────────────────────────────────────────┐
│                  MUSE Storage Architecture                       │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   1. MUSE 학습 데이터 (GIDO 직접 관리)                            │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ .gido/muse/                                               │  │
│   │ ├── observations.jsonl    # 세션 관찰 기록                 │  │
│   │ ├── patterns.jsonl        # 발견된 패턴                    │  │
│   │ ├── instincts.jsonl       # 본능 데이터                    │  │
│   │ ├── soul.md               # 어시스턴트 정체성               │  │
│   │ ├── memory.md             # 영구 기억                      │  │
│   │ └── heartbeat.md          # 활동 로그                      │  │
│   └───────────────────────────────────────────────────────────┘  │
│                              │                                   │
│                              │ 검색 대상                         │
│                              ▼                                   │
│   2. QMD 인덱스 (도커 볼륨, 자동 생성)                           │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ Docker Volume: qmd-data                                   │  │
│   │ ├── code/                  # 소스 코드 인덱스               │  │
│   │ │   ├── embeddings/        # 벡터 임베딩                  │  │
│   │ │   └── bm25/              # BM25 인덱스                  │  │
│   │ └── docs/                  # 문서 인덱스                   │  │
│   │       ├── embeddings/      # 벡터 임베딩                  │  │
│   │       └── bm25/            # BM25 인덱스                  │  │
│   └───────────────────────────────────────────────────────────┘  │
│                              │                                   │
│                              │ HTTP API                          │
│                              ▼                                   │
│   3. 검색 통합 (GIDO 라우터)                                     │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ hybrid_search(query) {                                    │  │
│   │   // 코드 검색: QMD                                        │  │
│   │   code_results = qmd_client.query(query, "code")           │  │
│   │                                                          │  │
│   │   // 학습 데이터 검색: MUSE JSONL                          │  │
│   │   muse_results = jsonl_search(".gido/muse/observations")   │  │
│   │                                                          │  │
│   │   // 병합                                                  │  │
│   │   return merge_and_rerank(code_results, muse_results)     │  │
│   │ }                                                        │  │
│   └───────────────────────────────────────────────────────────┘  │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

**검색 범위:**

| 검색 대상 | 저장소 | 인덱스 위치 | 검색 방식 |
|----------|--------|-----------|----------|
| 소스 코드 | 로컬 파일 | QMD 도커 볼륨 | QMD HTTP API |
| 문서 (.md) | 로컬 파일 | QMD 도커 볼륨 | QMD HTTP API |
| MUSE 관찰 | `.gido/muse/*.jsonl` | MUSE 내부 | GIDO 직접 |
| MUSE 본능 | `.gido/muse/instincts.jsonl` | MUSE 내부 | GIDO 직접 |
| MUSE 기억 | `.gido/muse/memory.md` | MUSE 내부 | GIDO 직접 |

---

### 핵심 요약

**Q**: 도커 컨테이너가 로컬 코드를 어떻게 접근하나요?
**A**: **Volume Mount** - 호스트 `./`를 컨테이너 `/workspace`에 마운트

**Q**: 코드 변경 시 인덱스는 어떻게 갱신되나요?
**A**: **Watch Mode** - QMD가 파일 변경을 자동 감지하고 재인덱싱

**Q**: 컨테이너를 재시작하면 인덱스가 사라지나요?
**A**: **아니요** - `qmd-data` 볼륨에 지속 저장되어 유지됨

**Q**: MUSE 학습 데이터는 어디에 저장되나요?
**A**: **`.gido/muse/`** - GIDO가 직접 관리, QMD와 별개

---

### QMD 업그레이드 및 롤백 절차

**정기 업그레이드:**
```bash
# 1. 최신 이미지 pull
docker-compose pull qmd

# 2. 인덱스 백업
docker run --rm -v gido_qmd-data:/data -v $(pwd)/backup:/backup \
  alpine tar czf /backup/qmd-index-backup.tar.gz /data

# 3. 컨테이너 재시작
docker-compose up -d qmd

# 4. 건강성 확인
curl http://localhost:3719/health
```

**롤백 절차 (업그레이드 실패 시):**

| 단계 | 명령어 | 설명 |
|------|--------|------|
| 1 | `docker-compose stop qmd` | 문제 컨테이너 중지 |
| 2 | `docker tag ghcr.io/tobi/qmd:latest ghcr.io/tobi/qmd:failed` | 실패 이미지 태그 |
| 3 | `docker tag ghcr.io/tobi/qmd:previous ghcr.io/tobi/qmd:latest` | 이전 이미지 복원 |
| 4 | `docker-compose start qmd` | 컨테이너 시작 |
| 5 | `curl http://localhost:3719/health` | 건강성 확인 |
| 6 | 인덱스 손상 시 | `docker run --rm -v gido_qmd-data:/data -v $(pwd)/backup:/backup alpine tar xzf /backup/qmd-index-backup.tar.gz -C /` |

**GIDO 자동 폴백 (롤백 중에도):**
```
QMD 다운 ▶ GIDO 자동으로 키워드 검색 사용
              ▼
   사용자는 "검색 품질 낮음" 알림 수신
              ▼
   QMD 복구 시 자동으로 하이브리드 복귀
```

**이미지 버전 관리:**
```yaml
# docker-compose.yml (프로덕션)
services:
  qmd:
    image: ghcr.io/tobi/qmd:v1.2.3  # 특정 버전 고정
    # 또는
    image: ghcr.io/tobi/qmd:latest  # 최신 (개발)
```


**HTTP API 통신 (헬스체크 + 폴백):**
```rust
// src/muse/search/qmd_client.rs
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct QmdClient {
    base_url: String,
    client: Client,
    timeout: Duration,
    enabled: AtomicBool,  // 헬스체크 실패 시 비활성화
}

#[derive(Deserialize)]
pub struct QmdResponse {
    pub results: Vec<QmdResult>,
    pub query_time_ms: u64,
}

impl QmdClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            client: Client::new(),
            timeout: Duration::from_secs(5),
            enabled: AtomicBool::new(true),
        }
    }

    // 헬스체크
    pub async fn health_check(&self) -> bool {
        let result = self.client
            .get(format!("{}/health", self.base_url))
            .timeout(self.timeout)
            .send()
            .await;

        let is_healthy = result.is_ok();
        self.enabled.store(is_healthy, Ordering::SeqCst);

        if !is_healthy {
            warn!("QMD unavailable, falling back to keyword search");
        }

        is_healthy
    }

    // 폴백 포함 검색
    pub async fn query_with_fallback(&self, query: &str) -> Result<Vec<SearchResult>> {
        // QMD 활성화되고 헬스체크 통과 시
        if self.enabled.load(Ordering::SeqCst) && self.health_check().await {
            match self.query(query).await {
                Ok(response) => return Ok(response.results),
                Err(e) => {
                    warn!("QMD query failed: {}, falling back to keyword search", e);
                    self.enabled.store(false, Ordering::SeqCst);
                }
            }
        }

        // 폴백: JSONL 키워드 검색
        self.keyword_search(query).await
    }

    // QMD 직접 호출
    async fn query(&self, query: &str) -> Result<QmdResponse> {
        self.client
            .post(format!("{}/api/query", self.base_url))
            .json(&serde_json::json!({ "query": query }))
            .timeout(self.timeout)
            .send()
            .await?
            .json()
            .await
            .map_err(Into::into)
    }

    // 폴백: 키워드 검색 (JSONL grep)
    async fn keyword_search(&self, query: &str) -> Result<Vec<SearchResult>> {
        // JSONL 파일에서 직접 grep 검색
        // 구현은 Phase 2.2 (storage.rs)
        search_jsonl(query).await
    }
}
```

**장애 조치 흐름:**
```
User Query
     │
     ▼
QMD Health Check ───OK──▶ QMD Query ───OK──▶ Results
     │                      │
    Fail                   Fail
     │                      │
     ▼                      ▼
 ┌────────────────────────────────┐
 │  Fallback: Keyword Search     │
 │  - JSONL grep                 │
 │  - No semantic search         │
 │  - Warning to user            │
 └────────────────────────────────┘
```
            .map_err(Into::into)
    }
}
```

**OPTIONAL**: Feature flag `semantic-search`로 비활성화 가능

### Phase 8: 6-Layer Context + Dash Integration (4주) - Dash 영감, 수정됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P8.1 | `src/muse/context/layers.rs` | 6계층 정의 |
| P8.2 | `src/muse/context/retrieval.rs` | 하이브리드 검색 |
| P8.3 | `src/muse/context/injector.rs` | Claude Code 컨텍스트 주입 |
| P8.4 | `src/muse/knowledge.rs` | Knowledge vs Learnings |
| P8.5 | `src/muse/migration.rs` | 스키마 마이그레이션 |

**PREREQUISITE**: Phase 7 완료 필수

### Phase 9: MCP Server (2주) - QMD 영감, 복원됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P9.1 | `src/muse/mcp/server.rs` | MCP 서버 |
| P9.2 | `src/muse/mcp/tools.rs` | MCP tools |
| P9.3 | `.claude/settings.json` | MCP 설정 |

**CAN START**: Phase 7 완료 후 병렬 가능

### Phase 10: 웹 대시보드 (4주) - 수정됨, 원래 Phase 10, 재번호됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P9.1 | `web/src/pages/Hooks.tsx` | 훅 관리 UI |
| P9.2 | `web/src/pages/MuseDashboard.tsx` | MUSE 현황 |
| P9.3 | `web/src/pages/MuseInstincts.tsx` | 본능 관리 |
| P9.4 | `web/src/pages/MuseSearch.tsx` | 검색 UI |
| P9.5 | `web/src/pages/MuseMemory.tsx` | 메모리 UI |
| P9.6 | REST API | `/api/muse/*` |

**CAN START**: Phase 5 완료 후 병렬 가능

### Phase 11: Claude Code 스킬 (2주) - 수정됨, 원래 Phase 11, 재번호됨

| 작업 | 파일 | 설명 |
|------|------|------|
| P10.1 | `src/muse/claude.rs` | Claude Code 스킬 로직 |
| P10.2 | `.claude/SKILLS/gido-muse/SKILL.md` | 스킬 정의 |
| P10.3 | `src/muse/context/injector.rs` | 컨텍스트 자동 주입 |
| P10.4 | `src/commands/muse.rs` | slash command 핸들러 |

**PREREQUISITE**: Phase 8 완료 권장 (컨텍스트 시스템 필요)

---

## 6.1 수정된 타임라인 요약

| Phase | 기간 | 선행 조건 | 병렬 가능 |
|-------|------|-----------|-----------|
| P0: Foundation | 2주 | 없음 | ❌ |
| P1: Hook Infrastructure | 3주 | P0 완료 | ❌ |
| P2: Observer+Storage | 3주 | P1 완료 | ❌ |
| P2.5: Markdown | 2주 | P2 완료 | ❌ |
| P3: Analyzers | 4주 | P2 완료 | ❌ |
| P4: Generators | 3주 | P3 완료 | ❌ |
| P5: Feedback+CLI | 2주 | P4 완료 | ✅ (P4 완료 후) |
| P6: Instincts | 3주 | P3 완료 | ✅ (P3 완료 후) |
| P7: QMD Search | 5주 | P2 완료 | ✅ (P3-P6와 병렬) |
| P8: 6-Layer | 4주 | P7 완료 | ❌ |
| P9: MCP Server | 2주 | P7 완료 | ✅ (P8와 병렬) |
| P10: Web Dashboard | 4주 | P5 완료 | ✅ (P5 완료 후) |
| P11: Claude Skills | 2주 | P8 완료 | ✅ (P9-P10과 병렬) |

### 의존성 DAG (Directed Acyclic Graph)

```
                  ┌─────────────────────────────────────────────┐
                  │              CRITICAL PATH                   │
                  └─────────────────────────────────────────────┘
                           │
                           ▼
P0 (2w) ──────────▶ P1 (3w) ──────────▶ P2 (3w) ──────────▶ P2.5 (2w)
Foundation         Hooks              Storage            Markdown
                           │                                    │
                           │                                    ▼
                           │                              P3 (4w) ──────────▶ P4 (3w)
                           │                              Analyzers        Generators
                           │                                    │
                           │                    ┌─────────────┴───────┐
                           │                    │                     │
                           ▼                    ▼                     ▼
                       ┌───┴────┐          P6 (3w)                P5 (2w)
                       │  P7    │          Instincts              Feedback
                       │ (5w)   │               │                     │
                       │  QMD   │               │                     │
                       └───┬────┘               │                     │
                           │                    │                     │
                           ▼                    ▼                     ▼
                       P8 (4w) ─────────────────────────────────────────┘
                       6-Layer               (P3-P6 병렬 가능)
                           │
                    ┌──────┴─────┐
                    ▼            ▼
                 P9 (2w)      P10 (4w)
                 MCP          Web (P5 완료 필요)
                    │            │
                    └────┬───────┘
                         ▼
                      P11 (2w)
                      Claude Skills
```

**범례:**
- `──` : 필수 선행 관계
- `┌───┐` : 병렬 실행 가능
- **굵은 선** : Critical Path (최소 소요 시간)

**최소 순차 경로**: P0(2) → P1(3) → P2(3) → P2.5(2) → P3(4) → P4(3) → P7(5) → P8(4) = **26주**

**전체 기간**: **31주 (약 7.75개월)** - 병렬 실행 고려

**v2.0 vs v2.1**:
- v2.0: 23주 (비현실적)
- v2.1: 31주 (현실적, 버퍼 포함, MCP 복원 포함)

---

## 6.2 Phase별 테스트 커버리지 요구사항

> **목표**: 전체 프로젝트 80%+ 커버리지 달성 (Constitution K-TDD-002)

| Phase | 커버리지 목표 | 테스트 유형 | 필수 테스트 | 예시 파일 |
|-------|-------------|------------|------------|----------|
| P0 | 90%+ | Unit | 타입 정의, enum variants | `types_test.rs` |
| P1 | 85%+ | Unit + Integration | Hook 등록/실행, Matcher 평가 | `hooks/registry_test.rs` |
| P2 | 85%+ | Unit + Integration | JSONL CRUD, 상태 전이, 동기화 | `muse/storage_test.rs` |
| P2.5 | 80%+ | Unit + Integration | Markdown 파싱, 파일 I/O | `muse/markdown_test.rs` |
| P3 | 80%+ | Unit | Jaccard 유사도, GSP 알고리즘 | `muse/analyzers/jaccard_test.rs` |
| P4 | 75%+ | Integration | LLM 호출 mock, 스킬 생성 | `muse/generators/skill_test.rs` |
| P5 | 75%+ | Unit + Integration | 피드백 루프, CLI 명령 | `commands/muse_test.rs` |
| P6 | 75%+ | Unit | 도메인 클러스터링, 진화 로직 | `muse/domains_test.rs` |
| P7 | 80%+ | Integration + E2E | **QMD HTTP 통신**, 헬스체크, 폴백 | `muse/search/qmd_client_test.rs` |
| P8 | 75%+ | Integration | 6계층 컨텍스트 주입 | `muse/context/injector_test.rs` |
| P9 | 70%+ | Integration | MCP 툴 등록/호출 | `muse/mcp/server_test.rs` |
| P10 | 60%+ | E2E | 웹 대시보드 사용자 플로우 | `web/src/muse/*.test.tsx` |
| P11 | 70%+ | Integration | Claude 스킬 호출 | `muse/claude/skills_test.rs` |

**테스트 우선순위:**
1. **CRITICAL**: P0, P1, P2 (기초 인프라) → 85%+ 필수
2. **HIGH**: P7 (QMD 통신), P2.5 (동기화) → 80%+ 필수
3. **MEDIUM**: 나머지 Phase → 70-80% 권장

**테스트 전략:**
```rust
// P7 QMD 클라이언트 테스트 예시
#[tokio::test]
async fn qmd_health_check_failure_activates_fallback() {
    let client = QmdClient::new("http://unreachable:3719");

    // 헬스체크 실패 시
    assert!(!client.health_check().await);

    // 폴백 모드로 작동
    let results = client.query_with_fallback("test").await.unwrap();
    assert_eq!(results.source, SearchResultSource::Keyword);
}

#[tokio::test]
async fn qmd_query_success_returns_results() {
    let mock_server = MockQmdServer::start().await;
    let client = QmdClient::new(mock_server.url());

    let results = client.query_with_fallback("auth").await.unwrap();
    assert!(!results.is_empty());
    assert_eq!(results.source, SearchResultSource::QmdHybrid);
}
```

---

## 7. REST API

| Method | Endpoint | 설명 |
|--------|----------|------|
| GET | `/api/hooks` | 훅 목록 |
| POST | `/api/hooks` | 훅 생성 |
| GET | `/api/muse/status` | MUSE 현황 |
| GET | `/api/muse/patterns` | 패턴 목록 |
| GET | `/api/muse/instincts` | 🆕 본능 목록 |
| POST | `/api/muse/instincts/export` | 🆕 내보내기 |
| POST | `/api/muse/instincts/import` | 🆕 가져오기 |
| POST | `/api/muse/evolve` | 🆕 진화 실행 |
| GET | `/api/muse/rules` | 규칙 목록 |
| POST | `/api/muse/rules` | 규칙 추가 |
| GET | `/api/muse/errors` | 에러 패턴 |
| GET | `/api/muse/suggestions` | 제안 목록 |
| POST | `/api/muse/suggestions/:id/accept` | 제안 수락 |
| POST | `/api/muse/suggestions/:id/reject` | 제안 거부 |
| GET | `/api/muse/memory/search` | 🆕 메모리 검색 |
| POST | `/api/muse/memory/recall` | 🆕 컨텍스트 기억 |
| GET | `/api/muse/search` | 🆕 BM25 검색 |
| GET | `/api/muse/vsearch` | 🆕 Vector 검색 |
| GET | `/api/muse/query` | 🆕 하이브리드 검색 |

---

## 8. MCP Tools (QMD 영감)

| Tool | 설명 | 매개변수 |
|------|------|----------|
| `muse_search` | 빠른 BM25 키워드 검색 | query, collection?, min_score |
| `muse_vsearch` | 시맨틱 벡터 검색 | query, collection?, min_score |
| `muse_query` | 하이브리드 검색 + Re-ranking | query, collection?, min_score |
| `muse_get` | 문서/패턴/본능 조회 | id_or_path |
| `muse_instincts_list` | 모든 본능 목록 | domain? |
| `muse_memory_recall` | 현재 컨텍스트 기억 조회 | current_context |
| `muse_patterns` | 패턴 목록 | domain?, confidence? |
| `muse_suggest` | 대기 중 제안 | limit? |
| `muse_accept` | 제안 수락 | id |
| `muse_reject` | 제안 거부 | id |

---

## 9. 성공 지표

| 지표 | 목표 | 측정 |
|------|------|------|
| 패턴 감지율 | 80%+ | 수동 대비 자동 |
| 제안 수락률 | 70%+ | accepted / total |
| 에러 재발률 | 80% 감소 | 훅 적용 전후 |
| 훅 오버헤드 | <100ms | 실행 시간 |
| 검색 정확도 | 85%+ | NDCG@10 |
| 토큰 절감률 | 90%+ | 필터 적용 전후 |

### 9.1 LLM 비용 프로젝션

| Phase | LLM 사용처 | 빈도 | 예상 비용/월 | 유형 |
|-------|-----------|------|-------------|------|
| P4 (Generators) | 스킬/규칙 생성 | 주간 | $5-10 | ONEWAY (Claude) |
| P5 (Advisor) | 제안 생성 | 일일 | $10-20 | ONEWAY |
| Session Summary | 세션 종료 시 | 매일 | $5-15 | ONEWAY |
| P7 (QMD Expansion) | Query Expansion (선택) | 검색 시 | $2-5 | ONEWAY |
| P7 (QMD Re-ranker) | 로컬 모델 | 무료 | $0 | LOCAL (Qwen3-0.6B) |
| **합계 (MVP)** | - | - | **$20-50/월** | - |
| **합계 (v2.0)** | - | - | **$25-60/월** | - |

**비용 최적화 전략:**
1. **로컬 모델 우선**: Re-ranking은 Qwen3-0.6B (무료)
2. **캐싱**: 동일 쿼리는 24시간 캐시
3. **배치 처리**: 제안은 10개 단위로 배치 처리
4. **사용자 제어**: `--no-llm` 플래그로 LLM 사용 안 함

---

## 9.2 토큰 절감 전략 (QMD 핵심 영감)

### 문제: Claude Code의 "토큰 세금"

Claude Code는 질문할 때마다 `glob → grep → 여러 파일 Read` 패턴을 사용하면서, 실제 필요한 코드보다 **10배** 더 많은 코드를 읽습니다:

```
사용자: "인증 로직"
     │
     ▼
Claude: Glob("**/*auth*") → 50개 파일
     │
     ▼
Grep("jwt|token|login") → 20개 파일
     │
     ▼
Read(20개 전체 파일) → 2,700 토큰 ⚠️
     │
     ▼
실제 필요: 2개 파일, 250토큰
```

### 해결책: QMD 기반 "먼저 검색, 선택적으로 읽기"

```
사용자: "인증 로직"
     │
     ▼
Claude: qmd_search("auth logic") → 스니펫 5개 (100토큰)
     │
     ▼
관련 파일 확인: auth.ts, token.ts
     │
     ▼
Read(필요한 2개만) → 250토큰 ✅
```

### 실제 토큰 절감 효과

| 작업 | Claude Code만 | QMD 사용 | 절감률 |
|------|--------------|----------|--------|
| 인증 로직 찾기 | 2,700토큰 | 250토큰 | **91%** |
| 체크아웃 버그 수정 | 3,950토큰 | 400토큰 | **90%** |
| DB 스키마 파악 | 6,050토큰 | 400토큰 | **93%** |
| **평균** | - | - | **92%** |

### MUSE 토큰 절감 전략

```
┌─────────────────────────────────────────────────────────────────┐
│                    MUSE Token Optimization                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   1. QMD-style Search First                                      │
│      └── search/vsearch → snippet → selective Read               │
│                                                                   │
│   2. Memory Reuse                                                │
│      └── 세션 요약 재사용 → 중복 질문 방지                       │
│                                                                   │
│   3. Context Pruning                                             │
│      └── 4단계 필터링 (관련성, 신뢰도, 요약, 개수)               │
│                                                                   │
│   4. Instinct Compression                                        │
│      └── 본능을 요약으로 저장 → 전체 관찰 로그 대체             │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

### MCP 생태계 통합

| MCP Server | 목적 | GIDO와의 시너지 |
|------------|------|------------------|
| [qmd](https://github.com/tobi/qmd) | 로컬 코드 인덱스 | GIDO 코드 검색 |
| [gemini-oauth-mcp](https://github.com/insightflo/gemini-oauth-mcp) | Gemini 인증 | GIDO → Gemini |
| [glm-agent-mcp](https://github.com/hwandam77/glm-agent-mcp) | GLM API | GIDO → GLM-4 |
| GIDO MUSE MCP | 학습된 패턴 검색 | Claude Code ↔ GIDO |

**CLAUDE.md 설정 예시:**

```markdown
# Token Optimization Rules

## Search First, Read Later

파일을 읽기 전에 항상 GIDO MUSE 또는 qmd로 먼저 검색:

1. `gido muse search "keyword"` - BM25 키워드 검색 (80% 케이스)
2. `gido muse vsearch "concept"` - 시맨틱 검색 (키워드를 모를 때)
3. `gido muse query "복잡한 질문"` - 하이브리드 + 리랭킹 (복잡한 쿼리)

검색 결과로 관련 파일을 확인한 후, 필요한 파일만 Read하세요.

## Memory Reuse

이전 세션에서 학습한 내용은 `gido muse memory recall`로 먼저 확인하세요.
중복 질문은 토큰 낭비의 주요 원인입니다.
```

---

## 9.3 검색 기술 비교 분석: QMD vs Rig vs LlamaIndex

> **분석 목적**: 92% 토큰 절감을 달성하기 위한 최적의 검색 기술 선택

### 비교 대상

| 기술 | 언어 | 유형 | GitHub |
|------|------|------|--------|
| **QMD** | Node.js/TypeScript | 하이브리드 검색 엔진 | [tobi/qmd](https://github.com/tobi/qmd) |
| **Rig** | Rust | LLM 프레임워크 + 벡터 스토어 통합 | [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig) |
| **LlamaIndex** | Python | RAG 프레임워크 | [run-llama/llama_index](https://github.com/run-llama/llama_index) |

---

### 9.2.1 파이프라인 완성도 비교

**토큰 최적화 필수 파이프라인:**
```
Query Expansion → BM25 + Vector → RRF Fusion → Re-ranking → Position-Aware Blending
        ↑                  ↑               ↑            ↑                ↑
      30%향상          결합 효과       20%향상      15%향상         10%향상
```

| 구성요소 | QMD | Rig | LlamaIndex | 설명 |
|---------|-----|-----|------------|------|
| **BM25 검색** | ✅ FT S5 | ⚠️ Tantivy 직접 구현 | ✅ BM25Retriever | 전문 키워드 검색 |
| **Vector 검색** | ✅ Embedding | ⚠️ LanceDB/Qdrant 필요 | ✅ VectorStoreIndex | 시맨틱 유사도 검색 |
| **RRF Fusion** | ✅ 제공 (k=60) | ❌ 직접 구현 | ✅ QueryFusionRetriever | 순위 병합 알고리즘 |
| **Query Expansion** | ✅ LLM 기반 | ❌ 직접 구현 | ✅ num_queries=4 | 쿼리 다변화 |
| **LLM Re-ranking** | ✅ Qwen3-0.6B | ❌ 직접 구현 | ❌ 직접 구현 | 2차 정렬 |
| **Position-Aware** | ✅ 제공 | ❌ 직접 구현 | ❌ 직접 구현 | 순위 가중치 조정 |
| **파이프라인 완성도** | **100%** | **40%** | **60%** | - |

---

### 9.2.2 구현 부담 분석

#### QMD (Node.js/TypeScript)
```typescript
// 완성된 파이프라인 - 0일 추가 개발
import { QmdClient } from '@tobi/qmd';

const results = await qmd.query('authentication logic', {
  mode: 'hybrid',
  topK: 10,
  snippet: true
});
```
- **추가 개발**: 0일
- **GIDO 통합**: Docker HTTP API (localhost:3719)
- **토큰 절감**: 92% 검증됨

#### Rig (Rust)
```rust
// 60%를 직접 구현해야 함
use rig::{lancedb::LanceDB, embeddings::OpenAI};

// ❌ BM25 없음 - Tantivy 직접 구현 (3-5일)
// ❌ RRF 없음 - 알고리즘 직접 구현 (2-3일)
// ❌ Query Expansion 없음 - LLM 직접 호출 (3-5일)
// ❌ Re-ranking 없음 - ONNX 모델 직접 통합 (5-7일)
// ❌ Position-Aware 없음 - 직접 구현 (2-3일)

pub struct MuseHybridSearch {
    // 15-21일 추가 개발 필요
}
```
- **추가 개발**: 15-21일
- **GIDO 통합**: 네이티브 (동일 언어)
- **토큰 절감**: 미검증 (직접 구현 후 테스트 필요)

#### LlamaIndex (Python)
```python
# 40%를 직접 구현해야 함
from llama_index.retrievers import QueryFusionRetriever

retriever = QueryFusionRetriever(
    [vector_retriever, bm25_retriever],
    mode="reciprocal_rerank",  # ✅ RRF 제공
    num_queries=4,              # ✅ Query Expansion 제공
    use_async=True
)

# ❌ Re-ranking 없음 - 별도 구현 (5-7일)
# ❌ Position-Aware 없음 - 별도 구현 (2-3일)
```
- **추가 개발**: 7-14일
- **GIDO 통합**: FFI 또는 IPC (Python ↔ Rust)
- **토큰 절감**: 부분 검증 (RAG 시나리오에서만)

---

### 9.2.3 종합 비교표

| 항목 | QMD | Rig + Custom | LlamaIndex |
|------|-----|--------------|------------|
| **언어** | Node.js | ✅ Rust | ❌ Python |
| **BM25** | ✅ FT S5 | ⚠️ 직접 구현 | ✅ 제공 |
| **Vector** | ✅ Embedding | ⚠️ LanceDB 필요 | ✅ 제공 |
| **RRF Fusion** | ✅ 제공 | ❌ 직접 구현 | ✅ 제공 |
| **Query Expansion** | ✅ LLM 기반 | ❌ 직접 구현 | ✅ 기본 제공 |
| **LLM Re-ranking** | ✅ Qwen3-0.6B | ❌ 직접 구현 | ❌ 직접 구현 |
| **Position-Aware** | ✅ 제공 | ❌ 직접 구현 | ❌ 직접 구현 |
| **토큰 절감** | ✅ 92% 검증 | ❌ 미검증 | ⚠️ 부분 검증 |
| **추가 개발** | **0일** | **15-21일** | **7-14일** |
| **GIDO 통합** | Docker HTTP API | ✅ 네이티브 | ⚠️ FFI/IPC |
| **MCP 내장** | ✅ 제공 | ❌ 없음 | ⚠️ 서드파티 |
| **프로덕션 레디** | ✅ 사용자 있음 | ⚠️ 베타 | ✅ 사용자 있음 |

---

### 9.2.4 권장 사항

#### 🏆 **Phase 7: QMD 채택 (즉시 92% 토큰 절감)**

**이유:**
1. **완전한 파이프라인**: 모든 구성요소가 이미 구현됨
2. **검증된 토큰 절감**: 92% 실제 프로덕션에서 검증
3. **추가 개발 없음**: 0일 구현 시간
4. **MCP Server 내장**: Claude Desktop 즉시 통합

**구현 방식 (도커):**
```rust
// src/muse/search/qmd_client.rs
use reqwest::Client;

pub struct QmdClient {
    base_url: String,  // "http://localhost:3719"
    client: Client,
}

impl QmdClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            client: Client::new(),
        }
    }

    pub async fn query(&self, query: &str) -> Result<QmdResponse> {
        self.client
            .post(format!("{}/api/query", self.base_url))
            .json(&serde_json::json!({ "query": query }))
            .send()
            .await?
            .json()
            .await
            .map_err(Into::into)
    }
}
```

**도커 실행:**
```bash
# docker-compose up -d qmd
# → http://localhost:3719
```

#### 🔮 **Phase 11+: Rust 네이티브 (장기적 완성도)**

QMD 사용하면서 점진적으로 Rust 네이티브 구현:

```rust
// src/muse/search/rust_native.rs (미래 Phase 12)

use rig::{vector_store::lancedb::LanceDB};
use tantivy::{Index, query::QueryParser};

pub struct MuseNativeSearch {
    bm25: TantivyIndex,      // Tantivy BM25
    vector: LanceDB,         // Rig 통합
    reranker: QwenReranker,  // ONNX Re-ranking
}
```

**타임라인:**
- **Phase 7** (4주): QMD 통합 → 즉시 92% 토큰 절감
- **Phase 11+** (추가 4주): Rust 네이티브 → 생태계 완전 통합

---

### 9.2.5 기술별 세부 분석

#### QMD (tobi/qmd)
- **장점**: 완전한 파이프라인, 검증됨, MCP 내장, Docker로 독립 운영
- **단점**: 별도 컨테이너 실행 필요 (단점 아님 - 관심사 분리)
- **적합한 사용처**: 토큰 절감이 절대적인 Phase 7

#### Rig (0xPlaygrounds/rig)
- **장점**: Rust 생태계, 네이티브 통합, 10+ 벡터 스토어
- **단점**: 파이프라인 60% 미구현, 15-21일 추가 개발
- **적합한 사용처**: 장기적 Rust 네이티브 구현 (Phase 11+)

#### LlamaIndex (run-llama/llama_index)
- **장점**: RAG 생태계, QueryFusionRetriever 제공
- **단점**: Python 의존성, Re-ranking 미구현
- **적합한 사용처**: Python 기반 RAG 시스템과의 통합

---

### 9.2.6 결론

**현재 GIDO MUSE의 최적 전략:**

```
┌─────────────────────────────────────────────────────────────────┐
│                 MUSE Search Technology Roadmap                  │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   Phase 7 (4주)                 Phase 11+ (4주)                  │
│   ┌───────────────┐             ┌───────────────┐               │
│   │   QMD Hybrid  │ ─────────▶  │ Rust Native   │               │
│   │   Search      │   점진적     │ Search        │               │
│   │  (Docker)     │   마이그레이션 │   (rig)       │               │
│   └───────────────┘             └───────────────┘               │
│         │                               │                        │
│         ▼                               ▼                        │
│   ✅ 92% 토큰 절감              ✅ 네이티브 통합                 │
│   ✅ 0일 추가 개발              ✅ 단일 바이너리                 │
│   ✅ HTTP API                  ✅ Rust 생태계                    │
│   ✅ 독립 운영                  ✅ 내장 검색                      │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

**핵심 원칙:**
1. **토큰 절급 92%는 절대적 요구사항**: 사용자 명시 "토큰절감이 꼭필요한거야"
2. **시장 출시 먼저**: QMD로 빠르게 검증 후 Rust 네이티브로 이동
3. **위험 회피**: 미검증 솔루션으로 직접 구현하는 것은 15-21일 리스크

**Sources:**
- [0xPlaygrounds/rig - Rust LLM framework](https://github.com/0xPlaygrounds/rig)
- [run-llama/llama_index Discussion #9837 - Hybrid search](https://github.com/run-llama/llama_index/discussions/9837)
- [tobi/qmd - Hybrid search with token optimization](https://github.com/tobi/qmd)

---

### 9.3.7 Rust 네이티브 마이그레이션 로드맵 (Phase 11+)

> **목표**: QMD Docker 의존성 제거, 완전한 Rust 생태계 통합

#### 마이그레이션 조건 (Milestones)

| 마일스톤 | 조건 | 예상 타임라인 | 우선순위 |
|----------|------|--------------|----------|
| **M1: 기본 안정화** | Phase 7 프로덕션 3개월 운영 | +12주 | HIGH |
| **M2: 토큰 절감 검증** | 92% 절감 지표 달성 확인 | +8주 | CRITICAL |
| **M3: 사용자 피드백** | QMD 사용성 이슈 수렴 완료 | +4주 | MEDIUM |
| **M4: 기술 준비** | Rig 안정화, Tantivy 문서화 | 지속적 | HIGH |

#### 단계별 마이그레이션 계획

```
┌─────────────────────────────────────────────────────────────────┐
│           Rust Native Migration Timeline (Phase 11+)             │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│  Phase 11+ (a): 기초 모듈 교체 (6주)                             │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │ 1. Tantivy BM25 직접 구현                    (2주)         │  │
│  │ 2. LanceDB 연동 (rig-lancedb)                (2주)         │  │
│  │ 3. RRF Fusion 알고리즘 구현                  (1주)         │  │
│  │ 4. 기초 통합 테스트                          (1주)         │  │
│  └───────────────────────────────────────────────────────────┘  │
│                              │                                   │
│                              ▼                                   │
│  Phase 11+ (b): 고급 기능 추가 (8주)                             │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │ 5. Query Expansion (LLM)                   (2주)         │  │
│  │ 6. ONNX Re-ranking (Qwen3)                   (3주)         │  │
│  │ 7. Position-Aware Blending                  (1주)         │  │
│  │ 8. 성능 최적화 + 벤치마크                  (2주)         │  │
│  └───────────────────────────────────────────────────────────┘  │
│                              │                                   │
│                              ▼                                   │
│  Phase 11+ (c): 이전 & 폐기 (4주)                               │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │ 9. QMD → Rust 데이터 마이그레이션             (2주)         │  │
│  │ 10. docker-compose.yml에서 QMD 제거            (1주)         │  │
│  │ 11. 사용자 문서 업데이트 + 릴리스            (1주)         │  │
│  └───────────────────────────────────────────────────────────┘  │
│                                                                   │
│  합계: 18주 (약 4.5개월)                                          │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

#### 의사결정 트리

```
                  MUSE v2.0 출시 (Phase 7-10 완료)
                           │
                           ▼
                  ┌─────────────────────┐
                  │ 3개월 운영 평가     │
                  │ - 토큰 절감률       │
                  │ - 사용성            │
                  │ - 안정성            │
                  └─────────┬───────────┘
                            │
            ┌───────────────┴───────────────┐
            │                               │
        92% 달성                      92% 미달성
            │                               │
            ▼                               ▼
    ┌───────────────┐              ┌───────────────┐
    │ QMD 유지      │              │ QMD 최적화    │
    │ (성공)        │              │ 후 재평가     │
    └───────┬───────┘              └───────┬───────┘
            │                              │
            │ 6개월 후                   │
            ▼                              ▼
    ┌───────────────┐              ┌───────────────┐
    │ Rust Native  │              │ QMD 계속 사용  │
    │ 마이그레이션  │              │ (타협안)       │
    └───────────────┘              └───────────────┘
```

#### 기술 구현 예시 (Rig 기반)

```rust
// Phase 11+ (a): Rust 네이티브 검색 엔진
use rig::lancedb::LanceDB;
use tantivy::{Index, Searcher};
use qwen_onnx::Reranker;

pub struct MuseNativeSearch {
    bm25: TantivyIndex,           // Tantivy BM25
    vector: LanceDB,              // Rig 통합
    reranker: Option<Reranker>,   // ONNX (선택)
}

impl MuseNativeSearch {
    pub async fn hybrid_search(&self, query: &str) -> Vec<SearchResult> {
        // 1. Query Expansion (선택)
        let expanded = self.expand_query(query).await?;

        // 2. 병렬 BM25 + Vector
        let (bm25, vec) = tokio::join!(
            self.bm25.search(&expanded),
            self.vector.search(query)
        );

        // 3. RRF Fusion
        let fused = rrf_fusion(bm25, vec, k=60);

        // 4. Re-ranking (선택)
        match &self.reranker {
            Some(r) => r.rerank(&fused).await,
            None => Ok(fused),
        }
    }
}
```

#### 마이그레이션 체크리스트

- [ ] M1: QMD 프로덕션 3개월 안정 운영
- [ ] M2: 92% 토큰 절감 지표 달성
- [ ] M3: 사용자 피드백 분석 완료
- [ ] M4: Rig crate 안정화 확인 (v0.30+)
- [ ] Tantivy 문서 완성성 검토
- [ ] ONNX 런타임 성능 벤치마크
- [ ] 기존 QMD 인덱스 마이그레이션 도구
- [ ] 회귀 테스트 스위트 작성
- [ ] 롤백 계획 수립 (Rust → QMD)

**결론**: QMD로 빠르게 시작하고, 프로덕션 검증 후 Rust 네이티브로 점진적 마이그레이션

---

## 10. GIDO 시스템 설계 통합 (System Integration)

> **기존 GIDO 아키텍처와의 조화를 고려한 설계 원칙**

### 10.1 기존 GIDO 구조와의 정렬

| GIDO 구성요소 | MUSE 추가 기능 | 통합 방식 |
|--------------|--------------|-----------|
| `analyzers/` (AST 분석) | MUSE `analyzers/` (패턴 분석) | **분리 유지**: AST vs 행동 패턴 |
| `llm/` (API 클라이언트) | QMD 스타일 (임베딩, 리랭커) | **확장**: `llm/extensions/` |
| `.gido/specs/` | `.gido/muse/` | **공존**: 목적 다름 |
| `commands/` (30+ 커맨드) | `commands/muse.rs` | **확장**: 기존 패턴 준수 |
| `web/` (Axum + React) | MUSE UI 페이지 | **추가**: 기존 웹에 통합 |

### 10.2 저장소 전략: 단일 출처 원칙

**문제:** JSONL (기계) + Markdown (사람) 이중 저장소로 인한 불일명

**해결:** 삼층 저장소 아키텍처

```
┌─────────────────────────────────────────────────────────────────┐
│                    MUSE Storage Architecture                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   Layer 1: 기계용 (JSONL) - 빠른 검색, 자동 분석                  │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ observations.jsonl, patterns.jsonl, rules.jsonl             │  │
│   │ + SQLite FTS5 + Vector (QMD 인덱스)                       │  │
│   └───────────────────────────────────────────────────────────┘  │
│                              ↑ 동기화                           │
│   Layer 2: 사람용 (Markdown) - 직접 편집, Git 버전 관리          │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ soul.md, memory.md, heartbeat.md                           │  │
│   └───────────────────────────────────────────────────────────┘  │
│                              ↑                                  │
│   Layer 3: 검색/분석 - 두 계층 모두 활용                         │
│   ┌───────────────────────────────────────────────────────────┐  │
│   │ • 기계 검색: JSONL → 빠름                                   │  │
│   │ • 사람 검색: Markdown → 투명성                                 │  │
│   │ • 하이브리드: JSONL 검색 + Markdown으로 정리                 │  │
│   └───────────────────────────────────────────────────────────┘  │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

**쓰기 단일 출처 (Single Source of Truth):**
- 기록: `Hook → JSONL` (자동)
- 편집: `Markdown` (사람 수동)
- 동기화: `JSONL → Markdown` (자동, 세션 종료 시)

**읽기 우선순위:**
1. Markdown (사람이 직접 수정한 내용)
2. JSONL (자동 수집된 관찰)

### 10.2.1 저장소 상태 머신 (Storage State Machine)

```rust
// src/muse/sync.rs
pub enum StorageState {
    /// Fresh Observation - Hook에서 새로 관찰됨
    FreshObservation {
        timestamp: DateTime<Utc>,
        event_type: String,
    },

    /// Session Summary - 세션 종료 시 LLM 요약
    SessionSummary {
        date: String,
        observation_count: usize,
        key_patterns: Vec<String>,
    },

    /// Human Edit - 사용자가 Markdown 직접 수정
    HumanEdit {
        file: MarkdownFile,
        markdown_dirty: bool,  // true = Markdown이 JSONL보다 새로움
    },

    /// Pattern Promotion - 패턴 수락 3회 → instincts/로 승격
    PatternPromotion {
        pattern_id: String,
        confidence: f64,
    },
}

impl StorageState {
    pub fn transition(self) -> Result<()> {
        match self {
            StorageState::FreshObservation { .. } => {
                // Hook → observations.jsonl append
                // Markdown write 없음
            }
            StorageState::SessionSummary { .. } => {
                // LLM summarize → sessions/daily/{date}.jsonl
                // Key patterns → MEMORY.md sync
            }
            StorageState::HumanEdit { file, markdown_dirty } => {
                if markdown_dirty {
                    // 다음 read 시 Markdown > JSONL 우선
                    // Conflict resolution: 사용자 확인
                }
            }
            StorageState::PatternPromotion { .. } => {
                // instincts/personal/{id}.jsonl 쓰기
                // instincts/personal/{id}.md도 쓰기 (이중 저장)
            }
        }
        Ok(())
    }
}
```

**상태 전이 규칙:**

| 현재 상태 | 트리거 | 다음 상태 | 동작 |
|----------|--------|----------|------|
| Fresh | Hook 실행 | Fresh | `observations.jsonl`에 append |
| Fresh | 세션 종료 | Session | LLM 요약 → `sessions/daily/{date}.jsonl` |
| Session | 패턴 발견 | Human Edit | 주요 패턴 → `MEMORY.md` sync |
| Human Edit | 수락 3회 | Pattern | `instincts/personal/*.jsonl` + `.md` |
| Any | 충돌 발견 | Conflict | 사용자 확인 대기 |

### 10.3 gido_paths 중앙화

**MUSE는 모든 경로에 `crate::gido_paths::*` 사용 MUST**

```rust
// src/muse/paths.rs (신규 모듈)
use crate::gido_paths;

/// MUSE 데이터 디렉토리 (gido_paths 중앙화)
pub fn muse_dir() -> PathBuf {
    gido_paths::project_root()
        .join(".gido")
        .join("muse")
}

/// 각 Markdown 파일 경로
pub fn soul_md() -> PathBuf { muse_dir().join("soul.md") }
pub fn memory_md() -> PathBuf { muse_dir().join("memory.md") }
pub fn heartbeat_md() -> PathBuf { muse_dir().join("heartbeat.md") }

/// JSONL 파일 경로
pub fn observations_jsonl() -> PathBuf { muse_dir().join("observations.jsonl") }
pub fn patterns_jsonl() -> PathBuf { muse_dir().join("patterns.jsonl") }
```

### 10.4 LLM 모듈 확장 전략

**기존:** `src/llm/`는 외부 API 클라이언트
**추가:** MUSE는 내부 LLM 사용 (임베딩, 리랭킹)

```
src/llm/
├── mod.rs
├── client.rs              # 기존: Claude/OpenAI/Gemini wrapper
├── claude.rs              # 기존
├── openai.rs              # 기존
├── gemini.rs              # 기존
└── extensions/           # 🆕 MUSE/QMD 확장
    ├── mod.rs
    ├── embedding.rs      # 로컬 임베딩 (candle-core)
    ├── reranker.rs        # 로컬 리랭커 (qwen3)
    └── query.rs           # 로컬 쿼리 확장
```

**의존성 보장:**
- 외부 API: `llm::client::*`
- 내부 검색: `llm::extensions::*`

### 10.5 CLI 명령어 네임스페이스

**기존 패턴:** `gido <category> <action>`
```
gido spec new
gido code validate
gido check gate check
gido analyze complexity
```

**MUSE 확장:** 동일한 패턴 준수
```
gido muse status
gido muse patterns
gido muse instincts list
gido muse search <query>
```

**하위 명령어 구조:**
```
gido
├── muse
│   ├── status
│   ├── patterns
│   ├── instincts
│   │   ├── list
│   │   ├── export
│   │   └── import
│   ├── search
│   ├── memory
│   └── markdown
└── (기존 명령어들)
```

### 10.6 웹 대시보드 통합

**기존:** `GIDO/web/src/pages/`
**MUSE 추가:** 동일한 구조에 추가

```
web/src/pages/
├── SpecList.tsx              # 기존
├── SpecDetail.tsx           # 기존
├── Amen.tsx                  # 기존
├── Compliance.tsx            # 기존
├── MuseDashboard.tsx         # 🆕 MUSE 현황
├── MusePatterns.tsx          # 🆕 패턴 목록
├── MuseInstincts.tsx         # 🆕 본능 관리
├── MuseSearch.tsx            # 🆕 검색 UI
└── MuseMemory.tsx            # 🆕 메모리 UI
```

**REST API도 기존 `/api/` 하위에 추가:**
```
/api/muse/*     # MUSE 전용 API
/api/hooks/*    # 훅 인프라 API (기존)
/api/specs/*    # 스펙 API (기존)
```

### 10.7 구현 우선순위 재조정

| Phase | 내용 | 우선순위 | 이유 |
|-------|------|----------|------|
| P0 | 아키텍처 해결 | P0 | CRITICAL 이슈 해결 (MUSE v2.1 추가) |
| P1 | Hook Infrastructure | P0 | 인프라 기반 (MUSE 전제) |
| P2 | Observer + Storage | P0 | 데이터 수집 (MUSE 핵심) |
| P2.5 | Markdown Storage | P1 | 사람-readable 저장소 (LocalGPT) |
| P3 | Analyzers (Jaccard, GSP) | P1 | 패턴 감지 (기존 analyzers와 병렬) |
| P5 | Feedback + CLI | P1 | 사용자 인터페이스 |
| P11 | Claude Code 스킬 | P1 | Claude Code 통합 |
| P6 | Instincts + Evolution | P2 | 진화 시스템 |
| P7 | QMD Hybrid Search | P2 | 고급 검색 (토큰 절감) |
| P9 | MCP Server | P2 | Claude Desktop 연동 |
| P4 | Generators | P2 | 스킬/규칙 생성 |
| P8 | 6-Layer Context | P2 | Dash 통합 |
| P10 | 웹 대시보드 | P3 | UI (기존 웹 확장) |

**우선순위 설명:**
- **P0**: 필수 (없으면 MUSE 작동 불가)
- **P1**: 중요 (빠르면 가치 큼)
- **P2**: 개선 (있으면 좋음)
- **P3**: 선택 (나중에 해도 됨)

### 10.8 기존 GIDO 모듈과의 시너지

#### analyzers/ 모듈과의 관계

```
기존 analyzers/                    MUSE analyzers/
├── treesitter.rs    (AST)       ├── jaccard.rs      (패턴 유사도)
├── rust_analyzer.rs (AST)       ├── gsp.rs          (시퀀스 마이닝)
└── binary.rs        (ELF/PE)     └── error.rs        (에러 패턴)

시너지: treesitter로 추출한 AST → MUSE가 패턴 학습
```

#### llm/ 모듈과의 관계

```
기존 llm/                          MUSE 확장
├── client.rs        (Claude API)   └── extensions/
├── claude.rs        (Claude API)       ├── embedding.rs   (로컬 임베딩)
├── openai.rs        (OpenAI API)      ├── reranker.rs     (로컬 리랭커)
└── gemini.rs        (Gemini API)      └── query.rs        (쿼리 확장)

시너지: 외부 API는 llm/client, 내부 검색은 llm/extensions
```

### 10.9 회피 및 수정 사항

| 항목 | 기존 계획 | 수정 후 |
|------|----------|--------|
| 저장소 | JSONL만 | JSONL + Markdown 이중 저장소 |
| LLM 사용 | 외부 API만 | 외부 API + 내부 임베딩/리랭커 |
| 검색 | 없음 | QMD 하이브리드 (BM25 + Vector) |
| Claude Code | 없음 | 스킬 + MCP 서버 |
| 진화 | 없음 | Instincts → Capability |

---

## 11. 구현 고려사항 (Implementation Notes)

### 11.1 Hook 실행 속도 (Latency)

| 문제 | 해결책 |
|------|--------|
| 매 훅마다 임베딩/분석 실행 시 UX 저하 | Hook은 **Append-only 로깅만** 수행 |
| 임베딩 생성은 0.1~0.5초 소요 | 분석은 `gido muse analyze` 또는 세션 종료 시 배치 처리 |

```
Hook 실행 → observations.jsonl Append (< 10ms)
세션 종료 → 일괄 분석/임베딩 (비동기)
```

### 11.2 파일 동시성 (Concurrency)

| 문제 | 해결책 |
|------|--------|
| 여러 터미널에서 동시 쓰기 시 파일 손상 | `fs2` 크레이트로 **File Locking** 구현 |
| Race condition | Append-only + Atomic write 보장 |

### 10.3 바이너리 크기

| 문제 | 해결책 |
|------|--------|
| `fastembed` + ONNX 포함 시 수십 MB 증가 | `semantic-search` **Optional Feature** 분리 |
| MVP에서 불필요한 의존성 | v1.0은 키워드 검색만, v2.0에서 임베딩 추가 |

```toml
# Cargo.toml
[features]
default = []
semantic-search = ["fastembed"]  # Optional
```

### 11.4 LLM 비용 최적화

| Agent | 처리 방식 | 비용 |
|-------|----------|------|
| **Analyzer** | Rust 알고리즘 (Jaccard, GSP) | 무료 |
| **Generator** | LLM 호출 (스킬/규칙 생성) | 필요시만 |
| **Session Summary** | LLM 호출 (요약) | 세션 종료 시 1회 |
| **Query Expansion** | LLM 호출 (QMD) | v2.0 선택 |
| **Re-ranker** | 로컬 GGUF 모델 (QMD) | v2.0 선택 |

> **원칙**: 알고리즘 우선, LLM은 최종 단계에서만 제한적 호출

### 11.5 모델 의존성 (QMD 영감)

| 모델 | 목적 | 크기 | 선택 |
|------|------|------|------|
| embeddinggemma-300M | Vector embeddings | ~300MB | Optional (v2.0) |
| qwen3-reranker-0.6b | Re-ranking | ~640MB | Optional (v2.0) |
| query-expansion-1.7B | Query expansion | ~1.1GB | Optional (v2.0) |

---

## 12. 참조

### 12.1 기존 계획
- `docs/plans/2026-02-06-hook-system-and-indexing.md`

### 12.2 외부 참조
| 프로젝트 | 주요 영감 |
|----------|-----------|
| [humanplane/homunculus](https://github.com/humanplane/homunculus) | Instinct model, Hook-based observation, Export/Import |
| [agno-agi/dash](https://github.com/agno-agi/dash) | 6-layer context, Knowledge vs Learnings |
| [tobi/qmd](https://github.com/tobi/qmd) | **토큰 절감 92%**, Hybrid search, RRF fusion, MCP server |
| [localgpt-app/localgpt](https://github.com/localgpt-app/localgpt) | **Markdown 영구 저장소**, SOUL/MEMORY/HEARTBEAT 패턴 |
| [0xPlaygrounds/rig](https://github.com/0xPlaygrounds/rig) | Rust LLM framework, 10+ vector stores, **장기적 Rust 네이티브 구현** |
| [run-llama/llama_index](https://github.com/run-llama/llama_index) | QueryFusionRetriever, RRF fusion, **Python RAG 생태계** |
| [gemini-oauth-mcp](https://github.com/insightflo/gemini-oauth-mcp) | Gemini 인증 MCP |
| [glm-agent-mcp](https://github.com/hwandam77/glm-agent-mcp) | GLM-4 API MCP |

### 12.3 추가 참고 자료
- [You're Using Claude Code Wrong (Save 95% Tokens)](https://medium.com/@simonsruggi/youre-using-claude-code-wrong-here-s-how-to-save-95-of-tokens-db6114c1f4d6) - QMD 토큰 절감 전략
- [Show HN: LocalGPT](https://news.ycombinator.com/item?id=46930391) - LocalGPT HN 토론
- [LocalGPT Reddit Discussion](https://www.reddit.com/r/rust/comments/1qyvewg/localgpt_a_localfirst_ai_assistant_with/) - r/rust 토론
- [OpenClaw Capabilities Matrix](https://eastondev.com/blog/en/posts/ai/20260204-openclaw-capabilities-matrix/) - OpenClaw 기능 매트릭스

---

*MUSE v2.1: Memory-Understanding-Skill-Evolution - GIDO의 자기강화 학습 시스템*
*Dash, Homunculus, QMD, LocalGPT, Rig, LlamaIndex의 장점을 통합한 차세대 학습 플랫폼*
*v2.1: Phase 0 코드 스켈레톤, 저장소 상태 머신 명확화, MCP 복원, 검색 기술 비교 분석, 도커 운영, 테스트 커버리지, QMD 롤백, Rust 네이티브 로드맵, 31주 현실적 일정*
