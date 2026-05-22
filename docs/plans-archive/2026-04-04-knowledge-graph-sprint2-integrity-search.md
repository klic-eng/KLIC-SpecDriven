# Sprint 2: 매핑 무결성 + 검색 개선

> **기간**: 3주 | **출처**: UA `normalize-graph.ts`, `search.ts`, `llm-analyzer.ts`
>
> **v2 변경** (2026-04-05 재검토):
> - Phase 3 (2-Phase 분석)을 별도 스프린트로 분리 검토 가능
> - S2-09, S2-10은 범위가 넓어 후속 스프린트로 연기 선택지 있음
> - sha2는 이미 Cargo.toml에 존재하므로 새 의존성 불필요
> **상태**: draft | **선행 조건**: Sprint 1 완료

## 목표

1. 스펙-코드 매핑의 품질을 그래프 정규화로 자동 보장
2. `util search`를 퍼지 검색으로 고도화
3. GIDO 분석 명령어에 "Script-First, LLM-Second" 2-Phase 패턴 적용

## 출처 매핑

| GIDO 산출물 | UA 참조 | 차용 내용 |
|-------------|---------|----------|
| `knowledge_graph/normalize.rs` | `normalize-graph.ts` | ID 정규화, 매달린 참조 제거, 통계 리포트 |
| `search/fuzzy.rs` | `search.ts` | Fuse.js 패턴 → Rust 구현 (가중치 퍼지 검색) |
| `llm/prompt_builder.rs` | `llm-analyzer.ts` | 프롬프트 템플릿 + 방어적 JSON 파싱 |

## Phase 1: 그래프 정규화

### S2-01: `normalize_graph.rs` 구현

**파일**: `GIDO/src/knowledge_graph/normalize.rs` (신규)

UA `normalize-graph.ts:normalizeBatchOutput()` 패턴 차용:

```rust
pub struct NormalizeBatchResult {
    pub nodes: Vec<GidoNode>,
    pub edges: Vec<GidoEdge>,
    pub id_map: HashMap<String, String>,  // old_id → new_id
    pub stats: NormalizationStats,
}

pub struct NormalizationStats {
    pub ids_fixed: usize,
    pub complexity_fixed: usize,
    pub edges_rewritten: usize,
    pub dangling_edges_dropped: usize,
    pub dropped_edges: Vec<DroppedEdge>,
}

pub struct DroppedEdge {
    pub source: String,
    pub target: String,
    pub edge_type: String,
    pub reason: DropReason, // missing_source | missing_target | missing_both
}

/// 배치 정규화 파이프라인
/// 1. 노드 ID 정규화 (접두사 중복 제거, 슬래그 변환)
/// 2. 엣지 참조 재작성 (ID 변경에 따른 source/target 업데이트)
/// 3. 매달린 엣지 제거 (존재하지 않는 노드 참조)
/// 4. 복잡도 값 표준화
pub fn normalize_batch(nodes: Vec<GidoNode>, edges: Vec<GidoEdge>) -> NormalizeBatchResult
```

### S2-02: 매달린 참조(dangling) 제거

```rust
/// source 또는 target이 노드 집합에 없는 엣지 제거
pub fn remove_dangling_edges(
    nodes: &[GidoNode],
    edges: Vec<GidoEdge>,
) -> (Vec<GidoEdge>, Vec<DroppedEdge>) {
    let node_ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    // 각 엣지의 source, target이 node_ids에 있는지 검증
}
```

### S2-03: 별칭 정규화 테이블

UA `schema.ts:NODE_TYPE_ALIASES` + `EDGE_TYPE_ALIASES` 패턴:

```rust
/// LLM이 자주 생성하는 비표준 타입명 → GIDO 표준 타입
pub fn normalize_node_type_alias(raw: &str) -> Option<GidoNodeType> {
    match raw.to_lowercase().as_str() {
        // 노드 타입 별칭
        "spec" | "requirement" | "feature" | "req" => Some(GidoNodeType::Spec),
        "code_file" | "file" | "source" | "module" => Some(GidoNodeType::CodeFile),
        "code_function" | "function" | "class" | "method" | "fn" | "func" => Some(GidoNodeType::CodeFunction),
        "test" | "test_file" | "spec_test" => Some(GidoNodeType::Test),
        "config" | "configuration" | "setting" | "env" => Some(GidoNodeType::Config),
        _ => None,
    }
}

pub fn normalize_edge_type_alias(raw: &str) -> Option<GidoEdgeType> {
    match raw.to_lowercase().as_str() {
        "implements" | "realizes" | "fulfills" => Some(GidoEdgeType::Implements),
        "tested_by" | "has_test" | "covered_by" => Some(GidoEdgeType::TestedBy),
        "depends_on" | "depends" | "requires" | "needs" => Some(GidoEdgeType::DependsOn),
        "violates" | "breaks" | "infringes" => Some(GidoEdgeType::Violates),
        "covers" | "verifies" => Some(GidoEdgeType::Covers),
        "tier_groups" | "same_tier" => Some(GidoEdgeType::TierGroups),
        _ => None,
    }
}
```

### S2-04: 통계 리포트

```rust
/// 사용자 피드백용 정규화 결과 요약
pub fn format_normalization_report(stats: &NormalizationStats) -> String {
    format!(
        "정규화 완료: {}개 ID 수정, {}개 복잡도 수정, {}개 엣지 재작성, {}개 매달린 엣지 제거",
        stats.ids_fixed, stats.complexity_fixed, stats.edges_rewritten, stats.dangling_edges_dropped
    )
}
```

## Phase 2: 스펙 퍼지 검색

### S2-05: Rust 퍼지 검색 엔진

**파일**: `GIDO/src/search/fuzzy.rs` (신규)

UA `search.ts` (Fuse.js) 패턴을 Rust로 구현:

```rust
use std::collections::HashMap;

pub struct FuzzySearchEngine {
    items: Vec<SearchItem>,
}

struct SearchItem {
    id: String,
    fields: HashMap<String, String>,  // field_name → value
}

pub struct SearchOptions {
    pub types: Option<Vec<GidoNodeType>>,  // 노드 타입 필터
    pub limit: usize,                      // 최대 결과 수 (기본 20)
}

pub struct SearchResult {
    pub node_id: String,
    pub score: f64,  // 0.0 = 완벽 일치, 1.0 = 최악
    pub matches: Vec<FieldMatch>,
}

struct FieldMatch {
    pub field: String,
    pub indices: Vec<usize>,  // 매치 위치
}

/// 퍼지 검색 — 공백으로 분리된 토큰을 OR 조건으로 결합
/// Levenshtein 거리 기반으로 오타 허용
impl FuzzySearchEngine {
    pub fn search(&self, query: &str, options: &SearchOptions) -> Vec<SearchResult>
}
```

### S2-06: 검색 대상 확장

UA 가중치 패턴을 GIDO 스펙에 맞게 조정:

| 필드 | UA 가중치 | GIDO 가중치 | 설명 |
|------|----------|-----------|------|
| spec_id | 0.4 (name) | 0.5 | `G-SFR-AUTH-001` 정확 매칭 최우선 |
| name | 0.4 | 0.3 | 스펙/파일명 |
| tags | 0.3 | 0.2 | MVP, auth, api 등 |
| summary | 0.2 | 0.15 | 요구사항 요약 텍스트 |
| tier | — | 0.1 | MVP/Core/Product/RFP |

### S2-07: `util search` CLI 통합

**파일**: `GIDO/src/commands/util.rs` 수정

```rust
// 기존: grep 기반 단순 키워드 검색
// 개선: fuzzy search engine + 타입 필터

// gido util search "인증 보안" --type spec
// → G-SER-AUTH-001 (score: 0.12)
// → G-SFR-AUTH-002 (score: 0.18)
// → G-TER-AUTH-001 (score: 0.25)
```

### S2-08: 웹 대시보드 검색 API

**파일**: `GIDO/src/commands/web/handlers.rs` + `GIDO/web/src/`

```rust
// GET /api/search?q=인증&type=spec&limit=10
pub async fn search_specs(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> impl IntoResponse
```

## Phase 3: Script-First, LLM-Second 표준화

### S2-09: `analyze gap` 2-Phase화

**UA 패턴**: file-analyzer의 "스크립트로 구조 추출 → LLM이 의미적 분석"

```rust
// Phase 1 (Script): tree-sitter로 AST 분석
//   - 함수/클래스 시그니처 추출
//   - 임포트/익스포트 맵 구축
//   - 코드 복잡도 계산 (LOC, cyclomatic)
//   → StructuredAnalysis (JSON)

// Phase 2 (LLM): Phase 1 결과를 기반으로 의미적 분석
//   - "이 함수는 스펙 G-SFR-AUTH-001의 어떤 부분을 구현하는가?"
//   - 갭(누락 구현) 식별
//   → GapAnalysisResult (JSON)
```

### S2-10: `code review` 2-Phase화

```rust
// Phase 1 (Script): 정적 분석
//   - 복잡도 (cyclomatic, cognitive)
//   - DRY 위반 (중복 코드 블록)
//   - 함수 길이, 파일 길이
//   - dead code 후보 (미참조 함수/클래스)
//   → StaticAnalysisResult

// Phase 2 (LLM): Phase 1 결과를 기반으로 심층 리뷰
//   - 아키텍처 일관성
//   - 보안 패턴 위반
//   - 성능 이슈 후보
//   → ReviewResult
```

### S2-11: LLM 프롬프트 빌더 표준화

**파일**: `GIDO/src/llm/prompt_builder.rs` (신규)

UA `llm-analyzer.ts` 패턴 차용:

```rust
pub struct PromptTemplate {
    pub system: String,
    pub user_template: String,
    pub output_schema: Option<serde_json::Value>,
}

/// 방어적 JSON 파싱 — UA의 extractJson() 패턴
/// 1. ```json ... ``` 마크다운 펜스 추출
/// 2. 첫 번째 { ... } 객체 매칭
/// 3. fallback: 전체 응답을 JSON으로 파싱 시도
pub fn parse_llm_json_response(response: &str) -> Result<serde_json::Value>

/// 필드 타입 검증 + 기본값 설정
pub fn validate_and_fix_fields(
    data: &mut serde_json::Value,
    schema: &FieldSchema,
) -> Vec<ValidationIssue>
```

## 검증 기준

- [ ] 정규화 후 매핑 무결성 100% (dangling reference 0)
- [ ] 별칭 정규화: `func` → `CodeFunction`, `fulfills` → `Implements` 자동 변환
- [ ] "인증 보안" 퍼지 검색 → `G-SER-AUTH-*` 결과 반환 (score < 0.3)
- [ ] 오타 허용: "authntication" → "authentication" 결과 매칭
- [ ] gap 분석에서 Phase 1(tree-sitter)으로 LLM 호출 30-50% 절감
- [ ] LLM 응답 파싱: 마크다운 펜스로 감싸진 JSON도 정상 처리
- [ ] 기존 `util search` CLI 인터페이스 후방 호환

## 의존성

- **선행**: Sprint 1 (fingerprint, change_classifier)
- **후속**: Sprint 3 (레이어 감지), Sprint 4 (그래프 빌더)
