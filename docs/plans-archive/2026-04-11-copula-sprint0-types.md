# Copula Sprint 0: Types & Schema

> **목표**: Copula 모듈 구조 생성, 노드/엣지 타입 정의, URI 체계 확립, 저장소 통합

**기간**: 1주 | **의존성**: 없음 | **설계 참조**: [copula-design.md §2.1-2.2](./2026-04-11-gido-copula-design.md)

---

## 산출물

### 1. 모듈 구조

```
GIDO/src/muse/copula/
├── mod.rs           # pub 모듈 선언
├── types.rs         # CopulaNode, CopulaEdge, Confidence
├── schema.rs        # URI 체계, 노드/엣지 검증
├── store.rs         # CopulaStore (KgStore 진화)
└── uri.rs           # CopulaUriBuilder (KgUriBuilder 확장)
```

### 2. 노드 타입 (`types.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Spec,        // .gido/specs/*/requirements.md
    Decision,    // docs/plans/, design.md
    Experiment,  // .gido/sponte/ 결과
    Pattern,     // .gido/muse/ 학습 패턴
    Rule,        // .gido/config/constitution.toml
    Concept,     // 외부 문서, 도메인 지식
    Bug,         // 알려진 이슈
    Metric,      // 품질 지표 (TRUST, 커버리지)
    Code,        // 소스코드 엔티티 (함수, 클래스, 모듈) — S1 매핑 + S4+ 소스코드 인덱싱
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopulaNode {
    pub id: String,              // "gido://copula/spec/G-SFR-AUTH-001"
    pub label: String,           // "JWT 토큰 발급"
    pub node_type: NodeType,
    pub confidence: Confidence,
    pub confidence_score: f64,   // 0.0 ~ 1.0
    pub source: String,          // 원본 파일 경로
    pub community: Option<String>, // Leiden 감지 후 할당
    pub tier: Option<String>,    // MVP/Core/Product/RFP (spec만)
    pub summary: String,         // 1줄 요약
    pub fingerprint: Option<String>, // SHA256 (증분용)
    pub created_at: String,
    pub updated_at: String,
}
```

### 3. 엣지 타입 (`types.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EdgeType {
    DependsOn,      // 의존성 (스펙에 명시)
    Implements,     // 구현 관계 (코드에 스펙 ID)
    DerivedFrom,    // 파생 (기능적 연관)
    Contradicts,    // 모순 (검토 필요)
    Supersedes,     // 대체 (문서에 명시)
    ValidatedBy,    // 실험으로 검증 (Sponte Keep)
    InvalidatedBy,  // 실험으로 기각 (Sponte Discard)
    RelatedTo,      // 일반 연관 (INFERRED)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopulaEdge {
    pub id: String,              // "edge-{uuid}"
    pub source: String,          // 노드 ID
    pub target: String,          // 노드 ID
    pub edge_type: EdgeType,
    pub confidence: Confidence,
    pub confidence_score: f64,
    pub evidence: Option<String>, // 근거 설명
    pub created_at: String,
}
```

### 4. Confidence (`types.rs`)

```rust
/// 신뢰도 레벨 — Graphify에서 영감
///
/// | Level      | 조건                          | 기본 점수 | 범위      |
/// |------------|-------------------------------|-----------|-----------|
/// | EXTRACTED  | 코드/문서에 명시               | 1.0       | 고정      |
/// | INFERRED   | 기능적 연관 (직접 참조 없음)    | 0.6       | 0.4~0.9   |
/// | AMBIGUOUS  | 근거 불충분, 수동 검토 필요     | 0.2       | 0.1~0.3   |
///
/// `default_score()`는 기본값을 반환. 인덱서가 근거 강도에 따라
/// 범위 내에서 score를 조정할 수 있음 (예: INFERRED + 강한 근거 = 0.9).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Confidence {
    Extracted,   // 코드/문서에 명시 → 기본 1.0
    Inferred,    // 기능적 연관 → 기본 0.6, 범위 0.4~0.9
    Ambiguous,   // 근거 불충분 → 기본 0.2, 범위 0.1~0.3
}

impl Confidence {
    pub fn default_score(&self) -> f64 {
        match self {
            Self::Extracted => 1.0,
            Self::Inferred => 0.6,
            Self::Ambiguous => 0.2,
        }
    }

    /// 허용 범위 검증
    pub fn validate_score(&self, score: f64) -> bool {
        match self {
            Self::Extracted => (score - 1.0).abs() < f64::EPSILON,
            Self::Inferred => (0.4..=0.9).contains(&score),
            Self::Ambiguous => (0.1..=0.3).contains(&score),
        }
    }
}
```

### 5. URI 체계 (`uri.rs`)

```
gido://copula/spec/{spec-id}          # 스펙 노드
gido://copula/decision/{slug}         # 설계 결정
gido://copula/experiment/{exp-id}     # 실험 결과
gido://copula/pattern/{pattern-id}    # 학습 패턴
gido://copula/rule/{rule-id}          # 거버넌스 규칙
gido://copula/concept/{slug}          # 도메인 개념
gido://copula/bug/{bug-id}            # 알려진 이슈
gido://copula/metric/{metric-id}      # 품질 지표
gido://copula/code/{path}::{fn}       # 소스코드 엔티티 (S1 매핑 + S4+ 인덱싱)
gido://copula/edge/{edge-uuid}        # 엣지
gido://copula/tree/{community}        # PageIndex 트리
```

**저장소**: MuseStore `gido://copula/` scope (경로는 `gido_paths`가 해석하는 `.gido/copula/` 따름)

### 6. CopulaStore (`store.rs`)

KgStore를 진화시켜 Copula 전용 저장소로:

```rust
pub struct CopulaStore {
    muse: Arc<MuseStore>,
}

impl CopulaStore {
    pub fn new() -> Result<Self, String>;  // shared_muse_store()

    // 노드 CRUD
    pub async fn add_node(&self, node: &CopulaNode) -> Result<(), String>;
    pub async fn get_node(&self, id: &str) -> Result<Option<CopulaNode>, String>;
    pub async fn query_nodes(&self, filter: NodeFilter) -> Result<Vec<CopulaNode>, String>;
    pub async fn remove_node(&self, id: &str) -> Result<(), String>;  // tombstone

    // 엣지 CRUD
    pub async fn add_edge(&self, edge: &CopulaEdge) -> Result<(), String>;
    pub async fn get_edges(&self, node_id: &str) -> Result<Vec<CopulaEdge>, String>;
    pub async fn remove_edge(&self, id: &str) -> Result<(), String>;  // tombstone

    // 벌크
    pub async fn all_nodes(&self) -> Result<Vec<CopulaNode>, String>;
    pub async fn all_edges(&self) -> Result<Vec<CopulaEdge>, String>;
    pub async fn node_count(&self) -> usize;
    pub async fn edge_count(&self) -> usize;
}
```

---

## 수용 기준 (Acceptance Criteria)

- [ ] `muse/copula/` 모듈 4개 파일 생성
- [ ] `muse/mod.rs`에 `pub mod copula` 추가
- [ ] `CopulaNode`, `CopulaEdge`, `Confidence` 직렬화/역직렬화 테스트 통과
- [ ] `NodeType::Code` 변형이 존재하고 URI `gido://copula/code/{path}::{fn}` 생성 가능
- [ ] `Confidence::validate_score()` — INFERRED 0.9 통과, 1.0 실패 등 경계 테스트
- [ ] `CopulaUriBuilder`가 모든 노드/엣지 URI 생성 (Code 포함 9종)
- [ ] `CopulaStore::new()`가 `shared_muse_store()` 사용
- [ ] `add_node` / `get_node` / `query_nodes` round-trip 테스트
- [ ] 기존 `muse/kg.rs`의 `KgStore` 테스트가 여전히 통과 (독립 유지)
- [ ] `cargo clippy -- -D warnings` 통과
- [ ] `cargo test` 전체 통과

---

## 기존 코드와의 관계

| 기존 | Copula 관계 |
|------|-----------|
| `muse/kg.rs` (KgStore) | S0에서는 독립 유지, S1에서 CopulaStore로 대체 검토 (**S1 의사결정 포인트**) |
| `muse/scopes.rs` | `gido://copula/` scope 상수 추가 |
| `muse/shared_store.rs` | `CopulaStore::new()`에서 `shared_muse_store()` 호출 |
| `muse/scope_index.rs` | `gido://copula/` scope 인덱싱 자동 지원 |
| `gido_paths.rs` | `copula_dir()` — `.gido/copula/` 경로 함수 추가 (gido_paths 해석 따름) |

---

## 비고

- `muse/copula/`는 `muse/kg.rs`를 **대체**하지 않고 **병행** 시작. S1에서 CopulaStore가 KgStore 기능을 흡수할지 결정.
- 모든 타입은 `serde` 호환으로 memvid JSON 저장 가능.
- `fingerprint` 필드는 S1 증분 업데이트를 위해 미리 정의.
