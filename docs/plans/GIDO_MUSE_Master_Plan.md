# GIDO MUSE 마스터 계획서

> **Memory-Understanding-Skill-Evolution: 통합 훅 시스템 + 자기강화 학습**  
> 버전: 1.0.0 | 작성일: 2026-02-07  
> 참조: [humanplane/homunculus](https://github.com/humanplane/homunculus), [agno-agi/dash](https://github.com/agno-agi/dash)

---

## 1. 개요

### 1.1 MUSE란?

**MUSE (Memory-Understanding-Skill-Evolution)** 는 GIDO의 훅 인프라를 기반으로 구축되는 자기강화 학습 시스템입니다.

```
┌─────────────────────────────────────────────────────────────────┐
│                    GIDO MUSE Architecture                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│   Layer 3: MUSE Learning & Evolution                             │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │ Observer → Analyzer → Generator → Advisor → Feedback    │   │
│   │                                                          │   │
│   │ + Rules (간단한 규칙)  + Errors (에러 학습)              │   │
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

### 1.2 핵심 기능 (6대 목표)

| # | 기능 | 설명 |
|---|------|------|
| 1 | **프롬프트 자산화** | 모든 세션 데이터 JSONL 자동 기록 |
| 2 | **반복 패턴 감지** | Jaccard 유사도 + GSP 시퀀스 마이닝 |
| 3 | **맞춤 스킬 제안** | 반복 패턴 → SKILL.md 자동 생성 |
| 4 | **CLAUDE.md 규칙 제안** | 빈번 패턴 → 시스템 규칙 승격 |
| 5 | **에러 예방 훅 제안** | 에러 학습 → PreToolUse 훅 생성 |
| 6 | **자기강화 피드백 루프** | Accept/Reject 추적으로 품질 개선 |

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

# === 메모리 (세션 간 기억) ===
gido muse memory status      # 메모리 현황
gido muse memory recall      # 현재 컨텍스트 관련 기억 조회
gido muse memory sessions    # 세션 요약 목록
gido muse memory search <keyword>  # 기억 검색

# === 내부용 (훅에서 호출) ===
gido muse observe prompt
gido muse observe tool
gido muse observe error
gido muse analyze
gido muse memory load        # 세션 시작 시 메모리 로딩
gido muse memory save        # 세션 종료 시 요약 저장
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
│   │   ├── memory.rs             # 🆕 메모리 시스템
│   │   ├── rules.rs              # 간단한 규칙 관리
│   │   ├── errors.rs             # 에러 학습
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
│   └── muse/                     # MUSE 데이터 (JSON only)
│       ├── observations.jsonl    # 관찰 로그 (append-only)
│       ├── observations.archive/ # 오래된 로그 아카이브
│       ├── patterns.jsonl        # 감지된 패턴
│       ├── rules.jsonl           # 간단한 규칙
│       ├── errors.jsonl          # 에러 패턴
│       ├── suggestions.jsonl     # 제안
│       ├── feedback.jsonl        # 피드백 (append-only)
│       ├── sessions/             # 🆕 세션 메모리
│       │   ├── daily/            # 일별 세션 요약
│       │   └── summary.jsonl     # 전체 세션 요약
│       ├── memory-index.json     # 🆕 빠른 메모리 검색 인덱스
│       └── instincts/            # 학습된 본능
│           ├── personal/
│           └── inherited/
│
└── web/src/pages/
    ├── Hooks.tsx                 # 훅 관리 UI
    ├── MuseDashboard.tsx         # MUSE 현황
    ├── MusePatterns.tsx          # 패턴 목록
    ├── MuseRules.tsx             # 규칙 관리
    └── MuseSuggestions.tsx       # 제안 관리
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
│ Layer 3: MUSE Learning (gido muse)                             │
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
│ 2. memory-index.json에서 관련 키워드 검색              │
│ 3. 관련 instincts 로딩                                  │
│ 4. 최근 세션 요약 로딩                                  │
│ 5. 관련 rules 활성화                                    │
│                                                          │
│ → 컨텍스트에 "기억" 주입                               │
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
│ 3. memory-index.json 갱신 (키워드 추출)                 │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

#### 세션 요약 형식 (sessions/daily/*.jsonl)

```json
{
  "session_id": "ses_20260207_1430",
  "date": "2026-02-07",
  "duration_min": 45,
  "project": "GIDO",
  "files_touched": ["src/muse/memory.rs", "src/commands/muse.rs"],
  "summary": "MUSE 메모리 시스템 구현. 세션 요약 저장/로딩 기능 추가.",
  "learned": ["세션 간 컨텍스트 유지 패턴"],
  "errors_resolved": ["borrow checker 이슈"],
  "keywords": ["memory", "session", "muse", "context"]
}
```

#### 메모리 인덱스 (memory-index.json)

```json
{
  "keywords": {
    "memory": ["ses_20260207_1430", "instinct_session_context"],
    "TDD": ["ses_20260205_0900", "instinct_tdd_workflow", "pattern_p012"],
    "rust": ["ses_20260206_1100", "error_e003"]
  },
  "files": {
    "src/muse/": ["ses_20260207_1430"],
    "src/hooks/": ["ses_20260206_1500", "pattern_p008"]
  },
  "last_updated": "2026-02-07T15:00:00Z"
}
```

#### 메모리 검색 예시

```bash
# 현재 컨텍스트 기반 자동 회상
gido muse memory recall
# → "이전에 src/muse/ 작업 시 배운 것: ..."
# → "관련 instinct: session_context, error_handling"

# 키워드 검색
gido muse memory search "TDD"
# → 관련 세션, 패턴, 본능 목록
```

#### 컨텍스트 절감 전략 (Token Optimization)

메모리 로딩 시 토큰을 최소화하기 위한 4단계 필터링:

```
Memory Load 시 (SessionStart)
        │
        ▼
┌─────────────────────────────────────────────────────────┐
│ 1. 관련성 필터 (Relevance Filter)                       │
│    - 현재 프로젝트/파일 기반 필터링                    │
│    - memory-index.json 키워드 매칭                     │
│    - 관련 없는 메모리 제외                              │
├─────────────────────────────────────────────────────────┤
│ 2. 신뢰도 필터 (Confidence Filter)                      │
│    - confidence ≥ 0.5 이상만 로딩                       │
│    - 오래된 instinct는 감쇠 적용됨                     │
│    - 낮은 신뢰도 = 아직 검증 안됨 → 제외               │
├─────────────────────────────────────────────────────────┤
│ 3. 요약 우선 (Summary First)                            │
│    - 세션 요약 (1-2줄) 먼저 로딩                       │
│    - 상세 instinct는 필요시만 확장                     │
│    - 전체 observations 로딩 안함                       │
├─────────────────────────────────────────────────────────┤
│ 4. 개수 제한 (Limit)                                    │
│    - 최대 10개 메모리만 로딩                           │
│    - 우선순위: 최근 + 관련성 높은 것                   │
│    - 나머지는 on-demand 검색                            │
└─────────────────────────────────────────────────────────┘
        │
        ▼
   컨텍스트에 주입 (최소 토큰)
```

**절감 효과 예상:**

| 구분 | 필터 없이 | 필터 적용 | 절감률 |
|------|----------|----------|--------|
| 세션 메모리 | ~50개 로딩 | 10개 로딩 | 80% |
| instinct 상세 | 전체 내용 | 요약만 | 70% |
| observations | 전체 로그 | 로딩 안함 | 100% |
| **예상 총 토큰** | ~5000 | ~500 | **90%** |

**설정 옵션 (muse.toml):**

```toml
[memory]
max_load_count = 10              # 최대 로딩 개수
min_confidence = 0.5             # 최소 신뢰도
summary_first = true             # 요약 우선 로딩
expand_on_demand = true          # 필요시 상세 확장
archive_after_days = 7           # N일 후 아카이브

[memory.semantic]
enabled = false                  # v2.0에서 활성화
embedding_crate = "fastembed"    # Rust 임베딩 (ONNX 기반)
model = "AllMiniLML6V2"          # ~30MB
```

#### 시맨틱 검색 (v2.0 - Optional)

| 단계 | 검색 방식 | 구현 |
|------|----------|------|
| v1.0 | 키워드 매칭 | memory-index.json |
| v2.0 | 시맨틱 검색 | `fastembed` (Rust, ONNX 기반) |

---

## 6. 구현 로드맵

### Phase 1: Hook Infrastructure (2주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P1.1 | `src/hooks/types.rs` | HookEvent, Hook, Matcher |
| P1.2 | `src/hooks/registry.rs` | 훅 레지스트리 + JSON |
| P1.3 | `src/hooks/matcher.rs` | Matcher 파싱/평가 |
| P1.4 | `src/hooks/runner.rs` | 훅 실행 엔진 |
| P1.5 | `src/hooks/script.rs` | 스크립트 실행기 |
| P1.6 | `src/commands/hooks.rs` | 훅 관리 CLI |

### Phase 2: MUSE Observer + Storage + Memory (2주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P2.1 | `src/muse/observer.rs` | 관찰 데이터 수집 |
| P2.2 | `src/muse/storage.rs` | JSONL 저장/조회 |
| P2.3 | `src/muse/memory.rs` | 메모리 로딩/저장/검색 |
| P2.4 | `src/muse/rules.rs` | 규칙 관리 |
| P2.5 | `src/muse/errors.rs` | 에러 학습 |

### Phase 3: 분석 엔진 (3주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P3.1 | `src/muse/analyzers/jaccard.rs` | 프롬프트 클러스터링 |
| P3.2 | `src/muse/analyzers/gsp.rs` | 시퀀스 마이닝 |
| P3.3 | `src/muse/analyzers/error.rs` | 에러 패턴 분석 |

### Phase 4: 생성기 (2주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P4.1 | `src/muse/generators/skill.rs` | 스킬 생성 |
| P4.2 | `src/muse/generators/rule.rs` | CLAUDE.md 규칙 |
| P4.3 | `src/muse/generators/hook.rs` | PreToolUse 훅 |

### Phase 5: 피드백 + CLI (1주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P5.1 | `src/muse/feedback.rs` | Accept/Reject |
| P5.2 | `src/muse/confidence.rs` | 신뢰도 계산 |
| P5.3 | `src/commands/muse.rs` | MUSE CLI |

### Phase 6: 웹 대시보드 (2주)

| 작업 | 파일 | 설명 |
|------|------|------|
| P6.1 | `web/src/pages/Hooks.tsx` | 훅 관리 UI |
| P6.2 | `web/src/pages/MuseDashboard.tsx` | MUSE 현황 |
| P6.3 | `web/src/pages/MuseRules.tsx` | 규칙 관리 |
| P6.4 | REST API | `/api/muse/*` |

**총 기간: 12주**

---

## 7. REST API

| Method | Endpoint | 설명 |
|--------|----------|------|
| GET | `/api/hooks` | 훅 목록 |
| POST | `/api/hooks` | 훅 생성 |
| GET | `/api/muse/status` | MUSE 현황 |
| GET | `/api/muse/patterns` | 패턴 목록 |
| GET | `/api/muse/rules` | 규칙 목록 |
| POST | `/api/muse/rules` | 규칙 추가 |
| GET | `/api/muse/errors` | 에러 패턴 |
| GET | `/api/muse/suggestions` | 제안 목록 |
| POST | `/api/muse/suggestions/:id/accept` | 제안 수락 |
| POST | `/api/muse/suggestions/:id/reject` | 제안 거부 |

---

## 8. 성공 지표

| 지표 | 목표 | 측정 |
|------|------|------|

| 패턴 감지율 | 80%+ | 수동 대비 자동 |
| 제안 수락률 | 70%+ | accepted / total |
| 에러 재발률 | 80% 감소 | 훅 적용 전후 |
| 훅 오버헤드 | <100ms | 실행 시간 |

---

## 9. 구현 고려사항 (Implementation Notes)

### 9.1 Hook 실행 속도 (Latency)

| 문제 | 해결책 |
|------|--------|
| 매 훅마다 임베딩/분석 실행 시 UX 저하 | Hook은 **Append-only 로깅만** 수행 |
| 임베딩 생성은 0.1~0.5초 소요 | 분석은 `gido muse analyze` 또는 세션 종료 시 배치 처리 |

```
Hook 실행 → observations.jsonl Append (< 10ms)
세션 종료 → 일괄 분석/임베딩 (비동기)
```

### 9.2 파일 동시성 (Concurrency)

| 문제 | 해결책 |
|------|--------|
| 여러 터미널에서 동시 쓰기 시 파일 손상 | `fs2` 크레이트로 **File Locking** 구현 |
| Race condition | Append-only + Atomic write 보장 |

### 9.3 바이너리 크기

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

### 9.4 LLM 비용 최적화

| Agent | 처리 방식 | 비용 |
|-------|----------|------|
| **Analyzer** | Rust 알고리즘 (Jaccard, GSP) | 무료 |
| **Generator** | LLM 호출 (스킬/규칙 생성) | 필요시만 |
| **Session Summary** | LLM 호출 (요약) | 세션 종료 시 1회 |

> **원칙**: 알고리즘 우선, LLM은 최종 단계에서만 제한적 호출

---

## 10. 참조

- **기존 계획**: `docs/plans/2026-02-06-hook-system-and-indexing.md`
- **외부 참조**:
  - [humanplane/homunculus](https://github.com/humanplane/homunculus)
  - [agno-agi/dash](https://github.com/agno-agi/dash)

---

*MUSE: Memory-Understanding-Skill-Evolution - GIDO의 자기강화 학습 시스템*
