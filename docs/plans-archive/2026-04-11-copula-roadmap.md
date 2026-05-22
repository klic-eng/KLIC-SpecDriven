# Copula Roadmap — 사용자 지식 축적 엔진

> **Copula** (라틴어: "연결, 묶음") — 모든 프로젝트의 지식을 하나로 묶어
> 세션 넘어 사용자 도메인 전문성이 성장하는 **글로벌** 지식 축적 계층.
>
> **스코프**: Copula 데이터는 `gido_paths`가 해석하는 `.gido/` 위치를 따릅니다.
> `.gido/`가 프로젝트에 있으면 프로젝트 로컬, 글로벌에 있으면 글로벌.
> S4+에서는 등록된 모든 프로젝트의 지식을 통합 관리합니다.

**설계 문서**: [2026-04-11-gido-copula-design.md](./2026-04-11-gido-copula-design.md)
**이전 로드맵**: [archive/](./archive/) (Knowledge Graph 로드맵, Copula로 통합)

---

## Sprint 개요

| Sprint | 기간 | 내용 | 산출물 |
|--------|------|------|--------|
| **S0** | 1주 | Types & Schema | `muse/copula/` 모듈, 노드/엣지 타입, URI 체계 |
| **S1** | 1.5주 | Indexing Pipeline | `gido copula index`, specs→nodes, mappings→edges |
| **S2** | 1.5주 | 3-Layer Search | 커뮤니티 감지, PageIndex 트리, `gido copula query` |
| **S3** | 1주 | Analysis Tools | gaps, surprising, god-nodes, lint |
| **S4** | 1.5주 | Persistence & Integration | Auto-injection, MUSE/Sponte 연동, export |
| **S4+** | 2주 | **글로벌 확장** | 전체 소스코드 인덱싱, 사용자 지정 지식소스, 프로젝트 자동 분리 |
| **S5** | 2주 | **웹 시각화 (기본)** | React Flow 캔버스, REST API, 그래프 렌더링 |
| **S5+** | 2주 | **웹 인터랙션** | Focus, Diff, 검색 하이라이트, 투어, 사이드바 |

**총 기간**: ~12.5주 | **임베딩**: 연기 (Vectorless 철학 유지)

---

## 의존성 그래프

```
S0 (Types)
  ↓
S1 (Indexing — GIDO 소스)
  ↓
S2 (Search) ←── S3 (Analysis)
  ↓                ↓
  └──────→ S4 (Persistence) ←───┘
                ↓
          S4+ (글로벌 확장)
                ↓
          S5 (웹 시각화 — 기본 렌더링)
                ↓
          S5+ (웹 인터랙션)
```

- S0 → S1: 타입 없이 인덱싱 불가
- S1 → S2: 인덱싱 결과 없이 검색 불가
- S1 → S3: 분석은 인덱싱된 그래프 필요
- S2 + S3 → S4: 영속 계층은 검색+분석 완료 후
- S4 → S4+: 글로벌 확장은 GIDO 내부 안정화 후
- S4+ → S5: 웹 시각화는 백엔드 안정화 후 (S4의 export JSON 기반)
- S5 → S5+: 인터랙션은 기본 렌더링 완료 후

---

## 모듈 구조 (S5+ 완료 시)

```
GIDO/src/muse/copula/
├── mod.rs
├── core/               # S0: 타입, 스키마, 저장소, URI
│   ├── types.rs
│   ├── schema.rs
│   ├── store.rs
│   └── uri.rs
├── indexers/            # S1: GIDO 소스 인덱서
│   ├── mod.rs
│   ├── orchestrator.rs
│   ├── spec_indexer.rs
│   ├── mapping_indexer.rs
│   ├── muse_indexer.rs
│   ├── sponte_indexer.rs
│   ├── config_indexer.rs
│   ├── docs_indexer.rs
│   └── data_indexer.rs
├── search/              # S2: 검색 엔진
│   ├── community.rs
│   ├── tree.rs
│   ├── search.rs
│   └── budget.rs
├── analysis/            # S3: 분석 도구
│   ├── analyzer.rs
│   ├── gaps.rs
│   ├── surprising.rs
│   ├── god_nodes.rs
│   └── lint.rs
├── integration/         # S4: 영속성 & 연동
│   ├── injection.rs
│   ├── pipeline.rs
│   ├── export.rs
│   ├── diff.rs
│   └── snapshot.rs
├── global/              # S4+: 글로벌 확장
│   ├── global_indexer.rs
│   ├── source_watcher.rs
│   ├── lang_exclusions.rs
│   └── project_scope.rs
└── web/                 # S5: 웹 API 핸들러
    └── copula_handler.rs

GIDO/web/src/
├── components/copula/   # S5: React Flow 시각화
│   ├── CopulaGraph.tsx        # 메인 그래프 캔버스
│   ├── nodes/                 # 커스텀 노드
│   │   ├── SpecNode.tsx       # spec → 파란 카드 + 티어 배지
│   │   ├── DecisionNode.tsx   # decision → 보라 카드
│   │   ├── ExperimentNode.tsx # experiment → 초록 카드
│   │   ├── PatternNode.tsx    # pattern → 노랑 카드
│   │   ├── RuleNode.tsx       # rule → 빨강 카드
│   │   ├── BugNode.tsx        # bug → 주황 카드
│   │   ├── MetricNode.tsx     # metric → 시안 카드
│   │   ├── ConceptNode.tsx    # concept → 회색 카드
│   │   └── CodeNode.tsx       # code → 짙은회 카드
│   ├── edges/
│   │   └── CopulaEdge.tsx     # 엣지 타입별 스타일
│   ├── layout.ts              # Dagre 레이아웃
│   ├── FilterPanel.tsx        # 노드/엣지 필터
│   └── hooks/                 # S5+ 인터랙션 훅
│       ├── useFocusMode.ts
│       ├── useDiffOverlay.ts
│       ├── useSearchHighlight.ts
│       └── useTourMode.ts
├── pages/
│   └── CopulaPage.tsx         # /copula 라우트
└── stores/
    └── copulaStore.ts         # Zustand 상태 관리
```

---

## Sprint별 상세 문서

| Sprint | 문서 | 상태 |
|--------|------|------|
| S0 | [copula-sprint0-types.md](./2026-04-11-copula-sprint0-types.md) | 설계 |
| S1 | [copula-sprint1-indexing.md](./2026-04-11-copula-sprint1-indexing.md) | 설계 |
| S2 | [copula-sprint2-search.md](./2026-04-11-copula-sprint2-search.md) | 설계 |
| S3 | [copula-sprint3-analysis.md](./2026-04-11-copula-sprint3-analysis.md) | 설계 |
| S4 | [copula-sprint4-persistence.md](./2026-04-11-copula-sprint4-persistence.md) | 설계 |
| S4+ | [copula-sprint4b-global.md](./2026-04-11-copula-sprint4b-global.md) | 설계 |
| S5 | [copula-sprint5-web-viz.md](./2026-04-11-copula-sprint5-web-viz.md) | 설계 |
| S5+ | [copula-sprint5b-web-interaction.md](./2026-04-11-copula-sprint5b-web-interaction.md) | 설계 |

---

## 기존 인프라 활용

| 기존 컴포넌트 | Copula 활용 | 스프린트 |
|--------------|-----------|----------|
| `MuseStore` (memvid) | 노드/엣지를 `gido://copula/` scope로 저장 | S0 |
| `KgStore` (`muse/kg.rs`) | Copula 그래프 엔진으로 진화 | S0 |
| `KgUriBuilder` | URI 빌더를 Copula 스키마로 확장 | S0 |
| `ScopeIndex` | `gido://copula/` scope 빠른 필터링 | S0 |
| `Tantivy FTS` | memvid 내장 BM25 검색 | S2 |
| `shared_muse_store()` | 싱글톤 저장소 접근 | S0 |
| `rust_analyzer.rs` | Rust 소스코드 구조 추출 | S4+ |
| `treesitter.rs` | Python/TS/JS/Go/Java 소스코드 파싱 | S4+ |
| `gido_paths.rs` | `copula_dir()` — `.gido/copula/` 경로 해석 (gido_paths 따름) | S4+ |

---

## KG 로드맵에서 흡수한 기능

| KG 스프린트 | Copula 스프린트 | 비고 |
|------------|----------------|------|
| S0 Foundation | S0 Types | 노드/엣지 타입으로 통합 |
| S1 Fingerprint | S1 Indexing | SHA256 캐시를 증분 업데이트에 통합 |
| S2 Integrity + Search | S2 Search | 3계층 검색으로 상위 호환 |
| S3 Architecture + Tour | S2 Search | 트리 구조 = PageIndex 투어 |
| S4 Graph + Viz | S3 + S4 | 분석 + export로 분산 |
| S4b Interaction | S4 Persistence | focus/diff는 diff 명령으로 |
| S5 Embeddings | 연기 | Vectorless 철학 |
| S6 Pipeline | S4 Persistence | MUSE/Sponte 자동 인덱싱 |

---

## 기술 스택

| 계층 | 기술 | 이유 |
|------|------|------|
| 그래프 엔진 | KgStore 진화 (memvid) | 기존 프로토타입 재사용 |
| 트리 인덱스 | PageIndex 알고리즘 (Rust) | Vectorless, 구조 보존 |
| 검색 | Tantivy (memvid 내장) | BM25, 한국어 지원 |
| 커뮤니티 감지 | Leiden (Rust 또는 휴리스틱) | Graphify 검증 접근 |
| 신뢰도 | EXTRACTED/INFERRED/AMBIGUOUS | 감사 추적 |
| 임베딩 | **없음** | PageIndex 철학 |
| 소스코드 파싱 | syn + tree-sitter | S4+ 전체 프로젝트 스캔 |
| 파일 감지 | notify 크레이트 | S4+ 자동 변경 감지 |

---

## 참조 프로젝트

| 프로젝트 | 핵심 기여 | Copula에 가져온 것 |
|----------|----------|-------------------|
| **Graphify** | 코드→지식그래프 | 그래프 구조, Confidence, Surprising connections |
| **PageIndex** | 문서→트리 인덱스 | 트리 구조, 3단계 검색, 토큰 예산, 자기검증 |
| **MindVault** | 3-Layer Retrieval | 3계층 검색 파이프라인, Auto-context injection |
