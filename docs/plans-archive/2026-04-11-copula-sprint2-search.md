# Copula Sprint 2: 3-Layer Search

> **목표**: 커뮤니티 감지, PageIndex 트리 구조화, 그래프→트리→본문 3계층 검색 구현

**기간**: 1.5주 | **의존성**: S1 | **설계 참조**: [copula-design.md §2.1-2.3](./2026-04-11-gido-copula-design.md)

---

## 산출물

### 1. 모듈 구조

```
GIDO/src/muse/copula/
├── (S0-S1 파일들)
├── community.rs       # 커뮤니티 감지 (Leiden/휴리스틱)
├── tree.rs            # PageIndex 트리 구조화
├── search.rs          # 3계층 검색 엔진
└── budget.rs          # 토큰 예산 관리
```

### 2. 커뮤니티 감지 (`community.rs`)

**전략**: Phase 1에서는 휴리스틱 기반, Phase 2에서 Leiden 알고리즘 검토.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Community {
    pub id: String,              // "auth", "payment", ...
    pub label: String,           // "인증 (Authentication)"
    pub node_ids: Vec<String>,
    pub cohesion: f64,           // 0.0 ~ 1.0 (내부 결속도)
    pub edge_count: usize,
    pub cross_edges: usize,      // 다른 커뮤니티와의 엣지 수
}

pub struct CommunityDetector;

impl CommunityDetector {
    /// 그래프에서 커뮤니티 감지
    ///
    /// 휴리스틱 (Phase 1):
    /// 1. spec 노드는 같은 스펙 디렉토리 기준으로 클러스터링
    /// 2. experiment/pattern은 관련 spec과 연결
    /// 3. 독립 노드는 "misc" 커뮤니티에 배정
    /// 4. oversized (>25% 전체 노드) → 2차 분할
    pub fn detect(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<Community>;
}
```

**휴리스틱 알고리즘**:

```
1. 각 spec 노드의 source 경로에서 디렉토리 추출 (예: "user-auth")
2. 같은 디렉토리의 spec → 동일 커뮤니티
3. depends_on/implements 엣지로 연결된 노드 → 같은 커뮤니티
4. experiment/pattern → 연결된 spec의 커뮤니티
5. 미할당 노드 → "misc" 커뮤니티
6. cohesion = 내부 엣지 / 전체 가능 엣지
```

### 3. PageIndex 트리 (`tree.rs`)

커뮤니티 내 지식을 계층적 트리로 구조화:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    pub title: String,
    pub node_id: String,        // PageIndex 호환 ID
    pub summary: Option<String>,
    pub content_ref: Option<String>,  // memvid URI (본문)
    pub confidence: Option<Confidence>,
    pub children: Vec<TreeNode>,
    pub token_estimate: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityTree {
    pub community_id: String,
    pub root: TreeNode,
    pub total_nodes: usize,
    pub total_tokens: usize,
    pub last_indexed: String,
}

pub struct TreeBuilder;

impl TreeBuilder {
    /// 커뮤니티의 노드/엣지 → PageIndex 트리
    ///
    /// 트리 구조:
    /// └─ {커뮤니티명}
    ///    ├─ 스펙 요구사항
    ///    │  ├─ G-SFR-AUTH-001: JWT 발급 (EXTRACTED)
    ///    │  └─ G-SFR-AUTH-003: 만료 처리 (INFERRED)
    ///    ├─ 구현 결정
    ///    │  ├─ OAuth2 선택 이유
    ///    │  └─ JWT vs Session 비교
    ///    ├─ 실험 결과
    ///    │  ├─ 만료시간 15분 (Keep)
    ///    │  └─ 리프레시 경쟁상태 (Fix)
    ///    └─ 알려진 함정
    ///       └─ 토큰 롤오버 edge case
    pub fn build(
        community: &Community,
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
    ) -> CommunityTree;
}
```

**노드 분류 로직**:

1. `NodeType::Spec` → "스펙 요구사항" 하위 트리
2. `NodeType::Decision` → "구현 결정" 하위 트리
3. `NodeType::Experiment` → "실험 결과" 하위 트리
4. `NodeType::Pattern` → "학습된 패턴" 하위 트리
5. `NodeType::Bug` → "알려진 함정" 하위 트리
6. `NodeType::Rule` → "거버넌스 규칙" 하위 트리
7. `NodeType::Metric` → "품질 지표" 하위 트리
8. `NodeType::Concept` → "도메인 개념" 하위 트리
9. `NodeType::Code` → "구현 엔티티" 하위 트리 (S4+ 글로벌 소스코드 인덱싱 시 활성)

트리 노드 정렬: Tier 순 (MVP → Core → Product → RFP), 그 다음 confidence 내림차순.

### 4. 3계층 검색 엔진 (`search.rs`)

```
Step 1: get_structure()  → 전체 트리 구조만 (~100 토큰)
         "어떤 커뮤니티에 어떤 정보가 있는지" 지도

Step 2: navigate()        → 관련 섹션 식별 (~100 토큰)
         질의와 관련된 트리 경로만 탐색

Step 3: get_content()     → 필요한 노드 본문만 (~800 토큰)
         실제 지식 내용 로드
```

```rust
pub struct CopulaSearch {
    store: CopulaStore,
    communities: Vec<Community>,
    trees: HashMap<String, CommunityTree>,
}

pub struct SearchResult {
    pub query: String,
    pub matched_communities: Vec<String>,
    pub matched_nodes: Vec<MatchedNode>,
    pub tokens_used: usize,
    pub budget_remaining: usize,
}

pub struct MatchedNode {
    pub node: CopulaNode,
    pub relevance: f64,        // 0.0 ~ 1.0
    pub path: Vec<String>,     // 트리 내 경로
    pub content: Option<String>,
}

impl CopulaSearch {
    pub fn new(store: CopulaStore) -> Result<Self, String>;

    /// 3계층 검색
    pub async fn search(&self, query: &str, budget: usize) -> Result<SearchResult, String>;

    /// Step 1: 구조만 반환
    pub fn get_structure(&self) -> String;

    /// Step 2: 질의 관련 섹션 식별
    pub fn navigate(&self, query: &str) -> Vec<TreeNode>;

    /// Step 3: 본문 로드
    pub async fn get_content(&self, node_ids: &[String]) -> Vec<(CopulaNode, String)>;

    /// 특정 커뮤니티 트리 반환
    pub fn community_tree(&self, community_id: &str) -> Option<&CommunityTree>;

    /// 커뮤니티 새로고침 (인덱싱 후 호출)
    pub async fn refresh(&mut self) -> Result<(), String>;
}
```

**검색 전략 (Vectorless)**:

1. **Tantivy FTS** (memvid 내장): 질의 키워드로 노드 검색
2. **트리 구조 매칭**: 질의 키워드가 트리 노드 title/summary와 매칭
3. **그래프 확장**: 매칭된 노드의 이웃 노드를 1-hop 확장
4. **신뢰도 가중**: EXTRACTED > INFERRED > AMBIGUOUS 순 우선

### 5. 토큰 예산 (`budget.rs`)

```rust
pub struct TokenBudget {
    pub max_per_node: usize,      // 기본: 20,000
    pub max_nodes_per_query: usize, // 기본: 10
    pub query_budget: usize,      // 기본: 1,000 (목표) / 최대 2,000 (--budget 플래그 시)
    pub summary_threshold: usize, // 기본: 200 (이하면 요약 생략)
}

impl TokenBudget {
    pub fn default() -> Self;
    pub fn with_budget(tokens: usize) -> Self;

    /// 토큰 예산 내에서 로드할 노드 선택
    pub fn select_nodes(
        &self,
        candidates: &[MatchedNode],
        budget: usize,
    ) -> Vec<&MatchedNode>;
}
```

---

## 자기검증 루프

PageIndex의 검증 메커니즘을 GIDO 품질 게이트와 연결:

```rust
impl CopulaSearch {
    /// 검색 결과 정확도 검증
    ///
    /// 기준:
    /// - 매칭된 노드가 질의와 의미적으로 관련 있는가?
    /// - 신뢰도 EXTRACTED 노드가 우선 매칭되었는가?
    /// - 토큰 예산을 초과하지 않았는가?
    pub fn verify_result(&self, result: &SearchResult) -> VerificationResult;
}

pub struct VerificationResult {
    pub accuracy: f64,          // 0.0 ~ 1.0
    pub passed: bool,           // accuracy >= 0.6
    pub issues: Vec<String>,
}
```

---

## CLI 명령어

```bash
# 검색 (3계층)
gido copula query "인증 관련 이슈"

# 깊이 탐색
gido copula query "JWT" --dfs

# 토큰 예산 지정
gido copula query "결정" --budget 1500

# 구조만 보기
gido copula structure

# 특정 커뮤니티 트리
gido copula community auth
gido copula community auth --verbose  # 본문 포함
```

---

## 수용 기준

- [ ] 커뮤니티 감지: 스펙 2개 이상 프로젝트에서 2개 이상 커뮤니티 생성
- [ ] 트리 빌드: 각 커뮤니티에 PageIndex 호환 트리 생성
- [ ] `copula query "JWT"` → 관련 노드 1개 이상 반환
- [ ] `copula structure` → 전체 트리 구조 JSON 출력
- [ ] `copula community auth` → auth 커뮤니티 트리 출력
- [ ] 토큰 예산 초과하지 않음 (기본 2000 토큰)
- [ ] `--budget` 플래그 동작
- [ ] 빈 그래프에서 쿼리 → 에러 없이 빈 결과
- [ ] 검증 루프: accuracy < 0.6이면 AMBIGUOUS 태깅
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과

---

## 성능 목표

| 메트릭 | 목표 |
|--------|------|
| 쿼리 응답 | < 500ms |
| 토큰/쿼리 | ~900 (기본 목표), 최대 2,000 (--budget 시) |
| 구조 로드 | < 100ms |
| 커뮤니티 감지 | < 1s (100 노드 이하) |

---

## `.gido/copula/` 업데이트 (경로는 gido_paths 해석 따름)

```
.gido/copula/
├── manifest.json       # (S1)
├── communities.json    # 감지된 커뮤니티 목록
└── trees/              # PageIndex 트리 (커뮤니티별)
    ├── auth.json
    └── payment.json
```
