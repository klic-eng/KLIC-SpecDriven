# GIDO Copula — 사용자 지식 축적 엔진 설계서

> **Copula** (라틴어: "연결, 묶음") — Graphify의 지식그래프 + PageIndex의 트리 인덱스를 융합하여,
> 모든 프로젝트의 지식이 세션 넘어서 성장하는 **글로벌** 지식 축적 계층.
>
> **글로벌 스코프**: Copula 데이터는 `gido_paths`가 해석하는 `.gido/` 위치를 따릅니다.
> `.gido/`가 프로젝트에 있으면 프로젝트 로컬, 글로벌에 있으면 글로벌.
> S4+에서는 등록된 모든 프로젝트의 지식을 통합 관리합니다.

---

## 1. 동기와 철학

### 1.1 문제

GIDO의 지식은 6곳에 파편화되어 있다:

```
.gido/specs/        → 요구사항 지식
.gido/muse/         → 학습 패턴, 본능 (MuseStore)
.gido/sponte/       → 실험 결과, 벨리프 (SponteStore)
.gido/data/         → 품질 추이, 리뷰 결과
.gido/config/       → 거버넌스 규칙 (constitution)
docs/plans/         → 설계 결정, 아키텍처
```

각각 저장은 되지만, **하나로 묶여서 검색**이 안 된다. 세션이 끝나면 AI가 맥락을 잃는다.

### 1.2 영감 원천

| 프로젝트 | 핵심 기여 | Copula에 가져온 것 |
|----------|----------|-------------------|
| **Graphify** | 코드 → 지식그래프 (노드/엣지, 신뢰도, 커뮤니티) | 그래프 구조화, Confidence 태깅, Surprising connections, Knowledge gaps |
| **PageIndex** | 문서 → 트리 인덱스 (목차/헤더 기반, Vectorless RAG) | 트리 구조 보존, 3단계 검색, 토큰 예산, 자기검증 루프 |
| **MindVault** | 3-Layer Retrieval (Search → Graph → Wiki) | 3계층 검색 파이프라인, Auto-context injection, ~900토큰/쿼리 |

### 1.3 핵심 철학

> **"코드 구조를 AI에게 알려준다" (MindVault/Graphify)**
> **"사용자의 도메인 전문성이 세션 넘어서 성장한다" (Copula)**

Copula는 GIDO의 스펙 중심 거버넌스 위에, **사용자 지식의 영속적 축적** 계층을 추가한다.

---

## 2. 아키텍처: Graphify + PageIndex 융합

### 2.1 이중 구조: 그래프 + 트리

```
┌─────────────────────────────────────────────────┐
│  Graphify 계층: 지식 → 그래프                    │
│                                                   │
│  노드 = 개념, 스펙, 결정, 패턴, 실험결과         │
│  엣지 = 의존성, 영향, 순서, 연관                  │
│  신뢰도 = EXTRACTED / INFERRED / AMBIGUOUS        │
│  커뮤니티 = Leiden 기반 관련 지식 클러스터        │
└──────────────────┬──────────────────────────────┘
                   │ 각 커뮤니티를
                   ▼
┌─────────────────────────────────────────────────┐
│  PageIndex 계층: 커뮤니티 → 트리                  │
│                                                   │
│  커뮤니티 내 지식을 계층적 트리로 구조화           │
│  요약 → 상세 → 본문 3단계로 검색                   │
│  노드당 토큰 예산 관리                             │
│  자기검증 루프 (60% 정확도 기준)                   │
└──────────────────┬──────────────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────────────┐
│  검색: 그래프 → 트리 → 본문 (~900 토큰/쿼리)     │
│                                                   │
│  Step 1: 그래프 탐색 → 관련 커뮤니티 발견         │
│  Step 2: 트리 탐색 → 관련 섹션 식별 (~100 토큰)   │
│  Step 3: 본문 로드 → 필요한 것만 (~800 토큰)       │
└─────────────────────────────────────────────────┘
```

### 2.2 Graphify 계층 상세

#### 노드 타입

| 노드 타입 | 설명 | 출처 | 예시 |
|----------|------|------|------|
| `spec` | 스펙 요구사항 | `.gido/specs/` | `G-SFR-AUTH-001` |
| `decision` | 설계 결정 | `docs/plans/`, 회의록 | "OAuth2 선택" |
| `experiment` | 실험 결과 | `.gido/sponte/` | "JWT 만료 15분 (Keep)" |
| `pattern` | 학습된 패턴 | `.gido/muse/` | "인증은 미들웨어에서" |
| `rule` | 거버넌스 규칙 | `.gido/config/` | `K-SPEC-001` |
| `concept` | 도메인 개념 | 외부 문서, 논문 | "PKCE 플로우" |
| `bug` | 알려진 이슈 | `.gido/data/` | "리프레시 경쟁상태" |
| `metric` | 품질 지표 | `.gido/data/trends/` | "TRUST 0.82" |
| `code` | 소스코드 엔티티 | 매핑, 소스코드 인덱싱 | "src/auth.rs::login" |

#### 엣지 타입

| 관계 | 설명 | 신뢰도 기준 |
|------|------|-----------|
| `depends_on` | 의존성 | EXTRACTED: 스펙에 명시 |
| `implements` | 구현 관계 | EXTRACTED: 코드에 스펙 ID |
| `derived_from` | 파생 | INFERRED: 기능적 연관 |
| `contradicts` | 모순 | AMBIGUOUS: 검토 필요 |
| `supersedes` | 대체 | EXTRACTED: 문서에 명시 |
| `validated_by` | 실험으로 검증 | EXTRACTED: Sponte Keep |
| `invalidated_by` | 실험으로 기각 | EXTRACTED: Sponte Discard |
| `related_to` | 일반 연관 | INFERRED: 기능적 유사성 |

#### Confidence 태깅 (Graphify에서 영감)

```toml
[G-SFR-AUTH-001]
files = [
  { path = "src/auth.rs::login", confidence = "EXTRACTED", score = 1.0 },
  { path = "src/token.rs::validate", confidence = "INFERRED", score = 0.7 },
]
```

| Confidence | 조건 | 점수 범위 |
|---|---|---|
| `EXTRACTED` | 코드에 스펙 ID 주석/문서 명시 | 1.0 |
| `INFERRED` | 기능적 연관은 있으나 직접 참조 없음 | 0.4-0.9 |
| `AMBIGUOUS` | 매핑 근거 불충분, 수동 검토 필요 | 0.1-0.3 |

#### 커뮤니티 감지

Graphify의 Leiden 알고리즘을 채용:
- 관련 지식 노드를 자동으로 클러스터링
- oversized 커뮤니티 (>25% 노드)는 2차 Leiden으로 분할
- Cohesion score로 커뮤니티 내 결속도 측정

#### Surprising Connections (Graphify에서 영감)

다른 커뮤니티 간의 예상치 못한 엣지를 감지:

```
🔍 Surprising: "결제" 커뮤니티 → "인증" 커뮤니티
  엣지: G-SFR-PAY-001 --depends_on--> G-SFR-AUTH-001
  신뢰도: INFERRED (0.6)
  → 크로스 커뮤니티 의존성, 영향 분석 필요
```

### 2.3 PageIndex 계층 상세

#### 트리 구조화

각 커뮤니티를 PageIndex 방식으로 계층화:

```json
{
  "community": "인증",
  "tree": {
    "title": "인증 (Authentication)",
    "node_id": "0001",
    "summary": "JWT 기반 인증, OAuth2, 세션 관리",
    "nodes": [
      {
        "title": "스펙 요구사항",
        "node_id": "0002",
        "summary": "MVP 5개, Core 3개 요구사항",
        "nodes": [
          { "title": "G-SFR-AUTH-001: JWT 발급", "node_id": "0003", "confidence": "EXTRACTED" },
          { "title": "G-SFR-AUTH-003: 만료 처리", "node_id": "0004", "confidence": "INFERRED" }
        ]
      },
      {
        "title": "구현 결정",
        "node_id": "0005",
        "summary": "OAuth2 선택, JWT vs Session 토론 결과",
        "nodes": [
          { "title": "OAuth2 선택 이유", "node_id": "0006" },
          { "title": "JWT vs Session 비교", "node_id": "0007" }
        ]
      },
      {
        "title": "실험 결과",
        "node_id": "0008",
        "summary": "4개 실험, 3개 Keep, 1개 Discard",
        "nodes": [
          { "title": "만료시간 15분 (Keep)", "node_id": "0009" },
          { "title": "리프레시 경쟁상태 (Fix)", "node_id": "0010" }
        ]
      },
      {
        "title": "알려진 함정",
        "node_id": "0011",
        "nodes": [
          { "title": "토큰 롤오버 edge case", "node_id": "0012" }
        ]
      }
    ]
  }
}
```

#### 3단계 검색 (PageIndex에서 영감)

```
Step 1: get_structure()  → 트리 구조만 (text 제외, ~100 토큰)
Step 2: navigate()        → 관련 섹션 식별
Step 3: get_content()     → 필요한 노드 본문만 (~800 토큰)
```

#### 자기검증 루프

PageIndex의 검증 메커니즘을 GIDO 품질 게이트와 연결:

```
지식 인덱싱
    ↓
검증 (정확도 >= 60%?)
    ├── Yes → 승인
    └── No → 수정 (최대 3회)
         ↓
         여전히 < 60% → AMBIGUOUS로 태깅, 사용자 확인 요청
```

#### 토큰 예산

| 설정 | 기본값 | 설명 |
|------|--------|------|
| `max_tokens_per_node` | 20,000 | 노드당 최대 토큰 |
| `max_nodes_per_query` | 10 | 쿼리당 최대 로드 노드 |
| `query_budget` | 2,000 | 전체 쿼리 토큰 예산 |
| `summary_threshold` | 200 | 이 값 미만은 요약 생략 |

### 2.4 지식 출처 매핑

| GIDO 데이터 | Copula 노드 타입 | 인덱싱 방식 |
|------------|-----------------|-----------|
| `.gido/specs/*/requirements.md` | spec | 헤더 파싱 → 트리 노드 |
| `.gido/specs/*/design.md` | decision | PageIndex 마크다운 파이프라인 |
| `.gido/muse/knowledge.muse` | pattern, instinct | MuseStore scope별 추출 |
| `.gido/sponte/*/memory.md` | experiment | 벨리프 섹션별 파싱 |
| `.gido/sponte/*/experiments.jsonl` | experiment | JSON → 노드/엣지 변환 |
| `.gido/config/constitution.toml` | rule | TOML 파싱 |
| `.gido/mappings/requirements.toml` | 엣지 (implements) | 매핑 → EXTRACTED/INFERRED 엣지 |
| `docs/plans/*.md` | decision | PageIndex 마크다운 파이프라인 |
| `.gido/data/trends/*.json` | metric | JSON → 타임라인 노드 |
| 외부 문서 (PDF, URL) | concept | PageIndex PDF 파이프라인 |

---

## 3. CLI 명령어

```bash
# === 인덱싱 ===
gido copula index                        # 프로젝트 전체 지식 → 그래프+트리
gido copula index docs/plans/            # 특정 경로 추가 인덱싱
gido copula index .gido/sponte/          # Sponte 결과 추가
gido copula index --update               # 증분 업데이트 (변경분만)
gido copula index --full                 # 전체 재인덱싱

# === 검색 (3계층) ===
gido copula query "인증 관련 이슈"       # 그래프→트리→본문
gido copula query "JWT" --dfs            # 깊이 탐색
gido copula query "결정" --budget 1500   # 토큰 예산 지정
gido copula explain "G-SFR-AUTH-001"     # 개념 설명

# === 분석 (Graphify) ===
gido copula gaps                         # 지식 공백 감지
gido copula surprising                   # 예상치 못한 연결
gido copula god-nodes                    # 과도한 의존성 노드
gido copula diff                         # 지식 변화 추적 (이전 스냅샷 vs 현재)

# === 구조 (PageIndex) ===
gido copula structure                    # 전체 트리 구조
gido copula community 인증               # 특정 커뮤니티 트리
gido copula community 인증 --verbose     # 본문 포함

# === 검증 ===
gido copula lint                         # 지식 일관성 검사
gido copula verify                       # 신뢰도 재검증

# === 내보내기 ===
gido copula export --obsidian            # Obsidian 호환 위키
gido copula export --html                # vis.js 인터랙티브 그래프
gido copula export --json                # graph.json
```

### 웹 대시보드 (S5)

```
GET /api/copula/graph          → 전체 그래프 (nodes + edges + communities)
GET /api/copula/structure      → 트리 구조 요약
GET /api/copula/communities    → 커뮤니티 목록
GET /api/copula/search?q=JWT   → 검색 결과
GET /api/copula/gaps           → 지식 공백
GET /api/copula/analysis       → 분석 리포트
GET /api/copula/health         → 건강 점수
GET /api/copula/diff?before=...&after=... → 시간별 diff
GET /api/copula/tour?community=auth → 커뮤니티 투어
POST /api/copula/index         → 수동 인덱싱 트리거

/copa                           → React Flow 그래프 캔버스
```

---

## 4. 데이터 구조

### 4.1 스토리지

```
.gido/copula/
├── graph.json                  # 전체 지식 그래프 (노드+엣지+커뮤니티)
├── graph.html                  # vis.js 인터랙티브 시각화
├── trees/                      # PageIndex 트리 (커뮤니티별)
│   ├── auth-community.json
│   ├── payment-community.json
│   └── ...
├── index.json                  # BM25 검색 인덱스 (Tantivy에서 export)
├── manifest.json               # SHA256 기반 증분 캐시
├── snapshots/                  # 시간별 그래프 스냅샷 (diff용)
│   ├── 2026-04-11.json
│   └── 2026-04-10.json
└── wiki/                       # Obsidian 호환 위키
    ├── INDEX.md
    ├── auth-community.md
    └── _concepts.json
```

### 4.2 그래프 스키마

```json
{
  "nodes": [
    {
      "id": "gido://copula/spec/G-SFR-AUTH-001",
      "label": "JWT 토큰 발급",
      "type": "spec",
      "community": "auth",
      "confidence": "EXTRACTED",
      "confidence_score": 1.0,
      "source": ".gido/specs/user-auth/requirements.md",
      "tier": "mvp",
      "summary": "WHEN 사용자가 유효한 자격증명을 제출하면 JWT 발급"
    }
  ],
  "edges": [
    {
      "source": "gido://copula/spec/G-SFR-AUTH-001",
      "target": "gido://copula/experiment/jwt-expiry-15min",
      "relation": "validated_by",
      "confidence": "EXTRACTED",
      "confidence_score": 1.0
    },
    {
      "source": "gido://copula/spec/G-SFR-PAY-001",
      "target": "gido://copula/spec/G-SFR-AUTH-001",
      "relation": "depends_on",
      "confidence": "INFERRED",
      "confidence_score": 0.6
    }
  ],
  "communities": {
    "auth": { "nodes": 12, "cohesion": 0.72 },
    "payment": { "nodes": 8, "cohesion": 0.58 }
  }
}
```

### 4.3 트리 스키마 (PageIndex 호환)

```json
{
  "community": "auth",
  "tree": {
    "title": "인증 (Authentication)",
    "node_id": "0001",
    "summary": "JWT 기반 인증 시스템",
    "prefix_summary": "MVP 5개 요구사항, 4개 실험, OAuth2 선택",
    "nodes": [
      {
        "title": "스펙 요구사항",
        "node_id": "0002",
        "summary": "MVP 5개, Core 3개",
        "prefix_summary": "JWT 발급, 만료처리, 리프레시, 로그아웃, 권한",
        "nodes": []
      }
    ]
  },
  "meta": {
    "total_nodes": 12,
    "total_tokens": 8400,
    "last_indexed": "2026-04-11T14:30:00Z"
  }
}
```

---

## 5. 기존 GIDO 인프라와의 통합

### 5.1 스토리지: memvid 활용

Copula는 새로운 저장소를 만들지 않고 기존 memvid 인프라를 활용:

| 컴포넌트 | 활용 방식 |
|----------|----------|
| `MuseStore` | 그래프 노드/엣지를 `gido://copula/` scope로 저장 |
| `KgStore` | 현재 비어있는 KG를 Copula가 채움 |
| `ScopeIndex` | `gido://copula/` scope로 빠른 필터링 |
| `Tantivy FTS` | memvid 내장 검색으로 BM25 대체 (더 강력) |
| `memvid Logic Mesh` | 현재 비활성 → Copula가 활성화할 근거 |

### 5.2 파이프라인: MUSE + Sponte 연동

```
MUSE 학습 파이프라인
    ↓ LearningEvent
    ├── PatternDetected → Copula pattern 노드 생성
    ├── BeliefUpdated   → Copula experiment 노드 업데이트
    └── ErrorObserved   → Copula bug 노드 생성

Sponte 실험 루프
    ↓ ExperimentResult
    ├── Keep   → validated_by 엣지 (EXTRACTED)
    ├── Discard → invalidated_by 엣지 (EXTRACTED)
    └── Crash  → AMBIGUOUS 태깅
```

### 5.3 스킬 연동

| 스킬 | Copula 연동 |
|------|-----------|
| `gido:code:ship` Step 1 | Copula 스펙 준수 검사 (신뢰도 기반) |
| `gido:spec:interview` | 인터뷰 결과가 자동으로 Copula에 축적 |
| `gido:analyze:review` | 주간 리뷰에 Copula 지식 변화 포함 |
| `gido:spec:sync` | 코드 변경 → Copula 엣지 업데이트 |
| `gido:verify` | 검증 전 Copula에서 관련 지식 자동 조회 |

---

## 6. Auto-Context Injection

MindVault의 핵심 기능을 GIDO hooks로 구현:

```
session-start 훅
    ↓
사용자 질문 감지 (10자 이상, / 명령어 아님)
    ↓
gido copula query "{질문}" --budget 2000
    ↓
관련 지식 자동 주입 (<copula-context>)
    ↓
AI가 맥락을 자연스럽게 참조
```

- 10자 미만 메시지 스킵
- `/` 명령어 스킵
- 5초 타임아웃
- 시스템 강제 (AI가 "자발적으로" 참조하는 것이 아님)

---

## 7. 구현 우선순위

### Phase 1: Foundation (인덱싱 + 검색)

| 단계 | 내용 | 의존성 |
|------|------|--------|
| 1.1 | `gido copula index` — specs → 그래프 노드 | MuseStore |
| 1.2 | 매핑 → 엣지 (EXTRACTED/INFERRED/AMBIGUOUS) | mappings/ |
| 1.3 | 커뮤니티 감지 (Leiden) | networkx 또는 Rust 구현 |
| 1.4 | `gido copula query` — 3계층 검색 | Tantivy + 트리 |
| 1.5 | 증분 업데이트 (`--update`) | SHA256 캐시 |

### Phase 2: Analysis (분석 + 검증)

| 단계 | 내용 | 의존성 |
|------|------|--------|
| 2.1 | `gido copula gaps` — 지식 공백 감지 | Phase 1 |
| 2.2 | `gido copula surprising` — 예상치 못한 연결 | Phase 1 |
| 2.3 | `gido copula god-nodes` — 과도한 의존성 | Phase 1 |
| 2.4 | `gido copula lint` — 일관성 검사 | Phase 1 |
| 2.5 | 신뢰도 자기검증 루프 | Phase 1 |

### Phase 3: Persistence (지속 + 연동)

| 단계 | 내용 | 의존성 |
|------|------|--------|
| 3.1 | Auto-context injection (hooks) | Phase 1, hooks |
| 3.2 | Sponte 결과 자동 인덱싱 | Phase 1, sponte |
| 3.3 | MUSE 패턴 자동 인덱싱 | Phase 1, muse |
| 3.4 | `gido copula diff` — 시간별 변화 추적 | Phase 1 |
| 3.5 | `gido copula export --obsidian` | Phase 1 |

### Phase 4: Web Visualization (그래프 시각화)

| 단계 | 내용 | 의존성 |
|------|------|--------|
| 4.1 | REST API 핸들러 (`/api/copula/*`) | Phase 1, Axum |
| 4.2 | React Flow 캔버스 + Dagre 레이아웃 | Phase 4.1 |
| 4.3 | 커스텀 노드 (9종 NodeType별 시각) | Phase 4.2 |
| 4.4 | 커스텀 엣지 (8종 EdgeType별 스타일) | Phase 4.2 |
| 4.5 | 필터 패널 (노드 타입/티어/신뢰도) | Phase 4.2 |
| 4.6 | `/copula` 라우트 + 사이드바 메뉴 | Phase 4.2 |

### Phase 5: Web Interaction (인터랙션)

| 단계 | 내용 | 의존성 |
|------|------|--------|
| 5.1 | Focus 모드 (1-hop 격리) | Phase 4 |
| 5.2 | Diff 오버레이 (변경 시각화) | Phase 4, S4 (snapshot) |
| 5.3 | 검색 하이라이트 (3단계 강도) | Phase 4, S2 (search) |
| 5.4 | 투어 모드 (커뮤니티 순차 탐험) | Phase 4 |
| 5.5 | 사이드바 상세 정보 (노드 타입별) | Phase 4 |
| 5.6 | 커뮤니티 Overview ↔ Detail 전환 | Phase 4 |

---

## 8. 기술 스택

| 계층 | 기술 | 이유 |
|------|------|------|
| 그래프 엔진 | memvid Logic Mesh 또는 NetworkX (via Rust FFI) | GIDO 생태계 통합 |
| 트리 인덱스 | PageIndex 알고리즘 (Rust 포팅) | 구조 보존, Vectorless |
| 검색 | Tantivy (memvid 내장) | BM25 대체, 한국어 지원 가능 |
| 커뮤니티 감지 | Leiden 알고리즘 | Graphify 검증된 접근 |
| 스토리지 | MuseStore (memvid) | 기존 인프라 재사용 |
| 신뢰도 | EXTRACTED / INFERRED / AMBIGUOUS | Graphify 감사 추적 |
| 임베딩 | **없음** (Vectorless) | PageIndex 철학 |
| **웹 시각화** | **React Flow (@xyflow/react) + Dagre** | **그래프 캔버스, 자동 레이아웃** |
| **상태 관리** | **Zustand** | **그래프 필터, Focus, Tour 상태** |
| **백엔드 API** | **Axum REST (`/api/copula/*`)** | **기존 웹 서버 인프라 재사용** |

---

## 9. 참조 프로젝트

| 프로젝트 | URL | 라이선스 | 핵심 기여 |
|----------|-----|---------|----------|
| Graphify | https://github.com/safishamsi/graphify | MIT | 지식그래프, 신뢰도, 커뮤니티, surprising connections |
| PageIndex | https://github.com/VectifyAI/PageIndex | MIT | 트리 인덱싱, Vectorless RAG, 자기검증 |
| MindVault | https://github.com/etinpres/mindvault | MIT | 3-Layer Retrieval, auto-context injection |
| memvid | (GIDO 내장) | — | 스토리지, FTS, Logic Mesh |

---

## 10. 핵심 차별화

| | MindVault | Graphify | PageIndex | **GIDO Copula** |
|---|---|---|---|---|
| **지식 원천** | 코드 + 문서 | 코드 + 문서 | PDF + Markdown | **스펙 + 코드 + 실험 + 학습 + 결정** |
| **구조화** | 검색+그래프+위키 | 그래프+커뮤니티 | 트리 인덱스 | **그래프 + 트리 (이중)** |
| **신뢰도** | 없음 | EXTRACTED/INFERRED/AMBIGUOUS | 검증 루프 | **신뢰도 + Sponte 벨리프** |
| **검색** | BM25 | BFS/DFS | 트리 탐색 | **그래프→트리→본문 (3계층)** |
| **임베딩** | 없음 | 없음 | 없음 | **없음 (Vectorless)** |
| **목적** | AI 세션 연속 | 코드 구조 이해 | 문서 구조화 | **사용자 도메인 전문성 축적** |
| **거버넌스** | 없음 | 없음 | 없음 | **스펙 준수 + 품질 게이트** |
