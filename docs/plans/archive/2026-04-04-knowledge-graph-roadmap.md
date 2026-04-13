# Knowledge Graph 도입 로드맵

> **시작일**: 2026-04-04 | **예정 완료**: 2026-07-18 (15주)
> **출처**: Understand-Anything (Lum1104/Understand-Anything) 프로젝트 분석
> **리뷰**: Ratio(CONFIRMED/REJECTED), Contra(REVISE), Radix(PIVOT_SCOPE) 3에이전트 검토 반영

## 개요

Understand-Anything의 지식 그래프 패턴을 GIDO 스펙 주도 개발 도구에 도입.
스펙-코드 관계를 그래프로 구축하고 시각화하여, 프로젝트 이해와 품질 관리를 자동화.

### 리뷰 기반 주요 변경 (vs 초안)

| 변경 | 이유 | 근거 |
|------|------|------|
| `graph/` → `knowledge_graph/` 모듈명 변경 | `analyzers/graph.rs` (68.9K) 기존 충돌 | Ratio CRITICAL |
| S5(임베딩) 연기 | `ort` 크레이트 stable 전부 yanked, RC만 존재 | Radix BLOCKER |
| S6 → Sponte 확장 (1주) | `sponte/orchestrator.rs` 등 기존 모듈 재사용 | Radix + Ratio |
| S3 LLM 동적 레이어 제외 | 2주 압축을 위해 휴리스틱만 구현 | Radix 제안 |
| Sponte 매핑 정정 | `dispatch.rs`는 프롬프트 빌더, `parallel.rs`가 병렬 실행 | Ratio REJECTED |
| `LlmClient` 구조체 직접 사용 | 실제는 trait 아닌 struct | Ratio HIGH |
| K-LAW_030 명시적 opt-in | Auto 모드에서 외부 API 전송 차단 | Contra HIGH |

## 스프린트 목록

| 스프린트 | 기간 | 문서 | 핵심 산출물 |
|----------|------|------|------------|
| **S0: 기반 설계** | 2주 | `2026-04-04-knowledge-graph-sprint0-foundation.md` | 타입 정의, 스키마 검증, Tier/SpecStatus 통합, analyze/ 리팩토링 |
| **S1: Fingerprint** | 2주 | `2026-04-04-knowledge-graph-sprint1-fingerprint.md` | 변경 감지, 증분 병합 |
| **S2: 무결성+검색** | 3주 | `2026-04-04-knowledge-graph-sprint2-integrity-search.md` | 정규화, 퍼지 검색, 2-Phase |
| **S3: 아키텍처+투어** | 2주 | `2026-04-04-knowledge-graph-sprint3-architecture-tour.md` | 휴리스틱 레이어, 온보딩, diff |
| **S4: 그래프+기본시각화** | 3주 | `2026-04-04-knowledge-graph-sprint4-graph-visualization.md` | 그래프 빌더, 기본 React Flow |
| **S4b: 인터랙션** | 2주 | `2026-04-04-knowledge-graph-sprint4b-interaction.md` | Focus, Diff 오버레이, 투어 모드 |
| **S6-light: Sponte 확장** | 1주 | `2026-04-04-knowledge-graph-sprint6-pipeline.md` | analyze full, 토큰 예산 |
| ~~S5: 임베딩~~ | **연기** | `2026-04-04-knowledge-graph-sprint5-domain-semantic.md` | ort stable 릴리스 후 재검토 |

## 타임라인

```
2026-04    ████████ S0 (기반 설계 — 2주)
2026-04~05 ████████████ S1 (Fingerprint + 변경 감지)
2026-05~06 ████████████████ S2 (무결성 + 검색)
2026-06    ████████████ S3 (아키텍처 + 투어 — 휴리스틱만)
2026-06~07 ████████████████ S4 (지식 그래프 + 기본 시각화)
2026-07    ████████████ S4b (인터랙션)
2026-07    ████ S6-light (Sponte 확장 + 토큰 예산)
```

## 재검토 변경 (2026-04-05)

| 변경 | 사유 | 근거 |
|------|------|------|
| S0 기간 1주 → 2주 | Tier/SpecStatus 통합, `analyze/` 리팩토링, `lib.rs` 등록 포함 | C5 (commands/analyze.rs 충돌 방지) |
| S0에 `commands/analyze/` 리팩토링 추가 | S3+S4 병렬의 필수 전제조건 | C5 (flat file 병렬 수정 불가) |
| Tier: `planning/types.rs` 재사용 명시 | 중복 정의 방지 | H4 |
| SpecStatus: canonical 정의를 `planning/types.rs`에 추가 | 3개 변종 충돌 해결 | C2 |
| S6 `AtomicF64` → `AtomicU64` CAS 루프 | `std::sync::atomic::AtomicF64` 미존재 | C4 |
| 총 기간 14주 → 15주 | S0 확장 | — |

## v2 변경 (2026-04-05 3에이전트 재검토 — Ratio/Contra/Radix)

### Ratio (논리 일관성) 발견 5건

| # | 심각도 | 발견 | 조치 |
|---|--------|------|------|
| R1 | CRITICAL | SpecStatus **3개** 변종(`reverse/types.rs`, `progress.rs`)인데 S0에서 "2개"로 기술. `progress.rs` 누락 | S0 v2에서 `GraphSpecStatus` 독립 enum으로 변경 |
| R2 | HIGH | `AnalyzerRegistry::get_analyzer(lang)` → 실제는 `get_analyzer(path: &Path)`. 시그니처 불일치 | S0-06 수정 완료 |
| R3 | HIGH | `MappingEntry`에 `coverage_score`, `description` 필드 미존재 | S4-03 수정 완료 |
| R4 | HIGH | `LlmClient::new()` 미존재. 실제는 `from_env()` | S6L-03 수정 완료 |
| R5 | MEDIUM | S4-11 Focus 모드 코드가 S4에 잔존, S4b와 중복 | S4에서 제거 완료 |

### Contra (적대적 도전) Risk Catalogue 14건 (상위 5건)

| # | 심각도 | 위험 | 완화책 |
|---|--------|------|--------|
| C1 | HIGH | S1 Fingerprint: Rust 미지원 → GIDO 자신의 파일 대부분 fallback STRUCTURAL | rust_analyzer.rs(syn)를 S1에 통합 추가 |
| C2 | HIGH | S3 `tour_generator.rs`가 `analyzers/`에 위치하나 `GidoKnowledgeGraph` 의존 → 순환 참조 | S0에 단방향 의존 규칙 명시 |
| C3 | HIGH | SpecStatus 3변종 통합이 S0 2주에 과도한 스코프 | 독립 `GraphSpecStatus` + 변환 함수로 축소 |
| C4 | HIGH | S2 `parse_llm_json_response`가 LLM 응답 내용 sanitize 안함 | validate_and_fix_fields에 경로 필드 sanitize 추가 |
| C5 | MEDIUM | S4 Dagre 동기 레이아웃이 메인 스레드 블로킹 | Web Worker 또는 elkjs 검토 |

### Radix (전략 피벗) 판정: **PIVOT_SCOPE**

| 항목 | 현재 | 제안 |
|------|------|------|
| S0 기간 | 2주 | 1주로 압축 (analyze/ 리팩토링은 S1과 병렬) |
| S2 Phase 3 | 포함 (3주) | 분리 → S2를 2주로 단축 |
| React Flow 리스크 | Week 8-10에 해소 | **Week 1에 PoC** 배치 |
| 총 기간 | 15주 | **12-13주** |

**공통 합의 (4건)**:
1. SpecStatus → 독립 `GraphSpecStatus` enum (통합 대신 변환 함수)
2. rust_analyzer.rs를 S1 Fingerprint에 통합 (Rust 파일 AST 분석)
3. 코드 예시-실제 불일치 3건 수정 (get_analyzer, MappingEntry, LlmClient)
4. S4-11을 S4에서 완전 제거, S4b로 이동

## 마일스톤

| 마일스톤 | 시점 | 성과 지표 |
|----------|------|----------|
| **M1: 스마트 동기화** | S1 완료 (5월초) | `analyze sync` LLM 호출 50%+ 절감 |
| **M2: 품질 자동화** | S2 완료 (5월말) | 매핑 무결성 자동 보장 + 퍼지 검색 |
| **M3: 프로젝트 이해** | S3 완료 (6월중) | 휴리스틱 레이어 감지 + 온보딩 투어 |
| **M4: 그래프 뷰** | S4 완료 (7월초) | 스펙-코드 그래프 기본 렌더링 |
| **M4b: 인터랙티브** | S4b 완료 (7월중) | Focus, Diff 오버레이, 투어 모드 |
| **M6: 원샷 분석** | S6-light 완료 (7월말) | `gido analyze full` + 토큰 예산 |

## UA 패턴 차용 매핑

| UA 모듈 | GIDO 스프린트 | 차용 내용 |
|---------|-------------|----------|
| `types.ts` | S0 | 노드/엣지 타입 시스템 (16→6 노드, 29→6 엣지 축소) |
| `schema.ts` | S0 | Zod 검증 → serde 검증, alias 정규화 |
| `fingerprint.ts` | S1 | AST 기반 3단계 변경 감지 (NONE/COSMETIC/STRUCTURAL) |
| `change-classifier.ts` | S1 | 결정 행렬 (SKIP/PARTIAL/ARCH/FULL) |
| `staleness.ts` | S1 | git diff staleness + 증분 병합 |
| `normalize-graph.ts` | S2 | 배치 정규화, 매달린 참조 제거 |
| `search.ts` | S2 | Fuse.js 퍼지 검색 → Rust 가중치 퍼지 |
| `llm-analyzer.ts` | S2 | 프롬프트 빌더 + 방어적 JSON 파싱 |
| `layer-detector.ts` | S3 | 10개 휴리스틱 레이어 (LLM 동적 레이어는 제외) |
| `tour-generator.ts` | S3 | Kahn's algorithm 위상정렬 투어 |
| `understand-diff` | S3 | 1-hop subgraph 영향 분석 |
| `graph-builder.ts` | S4 | 스펙+매핑 → KnowledgeGraph 생성 |
| dashboard (React Flow) | S4+S4b | 기본 렌더링(S4) + 인터랙션(S4b) 분리 |
| — | S6-light | Sponte 오케스트레이터 확장 (UA 패턴 불필요) |

## 의존성 그래프

```
S0 (기반 설계)
├── S1 (Fingerprint) ★ 최우선 구현
│   ├── S2 (무결성 + 검색)
│   │   ├── S3 (아키텍처 + 투어 + Diff) ← 2주, 휴리스틱만
│   │   └── S4 (그래프 + 기본 시각화) ← S2 이후, S3과 병렬 가능
│   │       └── S4b (인터랙션)
│   └── S6-light (Sponte 확장) ← S4b 완료 후, 1주
└── (모든 스프린트의 기반)

연기:
  S5 (임베딩) ← ort stable 릴리스 후 재검토
```

## 새로운 CLI 명령어

| 명령어 | 스프린트 | 설명 |
|--------|---------|------|
| `gido analyze graph` | S4 | 지식 그래프 생성 |
| `gido analyze full` | S6-light | 전체 분석 원샷 (Sponte 기반) |
| `gido analyze full --dry-run` | S6-light | 토큰 사용량 추정 (LLM 호출 없음) |
| `gido analyze incremental` | S6-light | 증분 분석 (fingerprint 기반) |
| `gido onboard` | S3 | 신규 팀원 온보딩 가이드 |

## 새로운 웹 대시보드 페이지

| 페이지 | 스프린트 | 설명 |
|--------|---------|------|
| `/graph` | S4 | 스펙-코드 지식 그래프 기본 시각화 |
| `/graph` (인터랙션) | S4b | Focus, Diff 오버레이, 검색, 투어 모드 |
| `/pipeline` | S6-light | 분석 진행률 + 토큰 사용량 |

## 법적 컴플라이언스 (K-LAW)

| 항목 | 적용 범위 | 상태 |
|------|----------|------|
| K-LAW_030 (`--allow-external-api`) | S5 임베딩 외부 API 전송 | **설계 완료** — S5에 opt-in 메커니즘 명시 |
| K-LAW_030 (기존 LLM 호출) | S2 `analyze gap`, S3 아키텍처 분석 | **KNOWN GAP** — 기존 `llm/` 모듈의 모든 LLM 호출이 동일 법적 리스크를 가짐. 본 로드맵 범위 외이며, 별도 컴플라이언스 스프린트에서 검토 필요 |
