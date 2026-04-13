# Copula Sprint 3: Analysis Tools

> **목표**: 지식 공백 감지, 예상치 못한 연결, 과도한 의존성 노드, 일관성 검사, 신뢰도 재검증

**기간**: 1주 | **의존성**: S1 (필수), S2 (부분 — `surprising.rs`만) | **설계 참조**: [copula-design.md §2.2](./2026-04-11-gido-copula-design.md)

**S2와의 관계**: `gaps.rs`, `god_nodes.rs`, `lint.rs`는 S1(노드/엣지)만으로 동작.
`surprising.rs`는 S2의 `Community` 구조체가 필요하므로 S2 완료 후 구현.
권장: S2와 병렬로 gaps/god_nodes/lint 먼저 구현, S2 완료 후 surprising 추가.

---

## 산출물

### 1. 모듈 구조

```
GIDO/src/muse/copula/
├── (S0-S2 파일들)
├── analysis.rs        # 분석 오케스트레이터
├── gaps.rs            # 지식 공백 감지
├── surprising.rs      # 예상치 못한 연결
├── god_nodes.rs       # 과도한 의존성 노드
└── lint.rs            # 일관성 검사
```

### 2. 지식 공백 감지 (`gaps.rs`)

**의미**: 인덱싱은 되었으나 매핑/검증이 없는 지식.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeGap {
    pub node_id: String,
    pub node_type: NodeType,
    pub gap_type: GapType,
    pub severity: GapSeverity,
    pub description: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapType {
    /// 스펙에 코드 매핑 없음
    UnmappedSpec,
    /// 스펙에 테스트 없음
    UntestedSpec,
    /// 스펙에 실험 검증 없음
    UnvalidatedSpec,
    /// 결정에 근거 문서 없음
    UndocumentedDecision,
    /// 고신뢰도 패턴에 스킬 미생성
    UnconvertedPattern,
    /// 오래된 지식 (90일+ 미업데이트)
    StaleKnowledge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GapSeverity {
    Critical,  // UnmappedSpec + MVP tier
    High,      // UnvalidatedSpec
    Medium,    // UntestedSpec
    Low,       // StaleKnowledge
}

pub struct GapDetector;

impl GapDetector {
    /// 전체 그래프에서 공백 감지
    pub fn detect(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<KnowledgeGap>;
}
```

**감지 규칙**:

| 조건 | Gap 유형 | 심각도 |
|------|----------|--------|
| Spec 노드에 `implements` 엣지 없음 | UnmappedSpec | Critical (MVP), Medium (나머지) |
| Spec 노드에 `validated_by` 엣지 없음 | UnvalidatedSpec | High |
| Pattern 노드 confidence >= 0.8 + 발생 3회+ → 스킬 없음 | UnconvertedPattern | Medium |
| Decision 노드에 `derived_from` 없음 | UndocumentedDecision | Low |
| 노드 updated_at이 90일+ 이전 | StaleKnowledge | Low |

### 3. 예상치 못한 연결 (`surprising.rs`)

**의미**: 다른 커뮤니티 간의 예상치 못한 엣지.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurprisingConnection {
    pub edge: CopulaEdge,
    pub source_community: String,
    pub target_community: String,
    pub surprising_score: f64,  // 높을수록 예상치 못함
    pub reason: String,
}

pub struct SurprisingDetector;

impl SurprisingDetector {
    /// 크로스 커뮤니티 엣지 중 예상치 못한 연결 감지
    ///
    /// 기준:
    /// - 다른 커뮤니티 간 depends_on (INFERRED)
    /// - AMBIGUOUS confidence 크로스 엣지
    /// - 직/간접 연결이 없는 노드 간의 갑작스러운 연결
    pub fn detect(
        communities: &[Community],
        edges: &[CopulaEdge],
    ) -> Vec<SurprisingConnection>;
}
```

**출력 예시**:
```
🔍 Surprising: "결제" → "인증"
  G-SFR-PAY-001 --depends_on--> G-SFR-AUTH-001
  신뢰도: INFERRED (0.6)
  → 크로스 커뮤니티 의존성, 영향 분석 필요
```

### 4. 과도한 의존성 노드 (`god_nodes.rs`)

**의미**: 너무 많은 노드가 의존하는 허브 노드.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodNode {
    pub node: CopulaNode,
    pub incoming_edges: usize,
    pub outgoing_edges: usize,
    pub risk_score: f64,       // 높을수록 위험
    pub dependents: Vec<String>,
}

pub struct GodNodeDetector;

impl GodNodeDetector {
    /// 과도한 의존성 노드 감지
    ///
    /// 기준:
    /// - incoming edges >= 5 (많은 것이 의존)
    /// - 해당 노드 변경 시 영향받는 노드 수
    /// - risk = incoming * confidence_score
    pub fn detect(
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
        threshold: usize,
    ) -> Vec<GodNode>;
}
```

### 5. 일관성 검사 (`lint.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintIssue {
    pub severity: LintSeverity,
    pub rule: String,
    pub description: String,
    pub location: String,      // 노드/엣지 ID
    pub fix_suggestion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LintSeverity {
    Error,    // 반드시 수정
    Warning,  // 권고
    Info,     // 정보
}

pub struct CopulaLinter;

impl CopulaLinter {
    /// 지식 그래프 일관성 검사
    pub fn lint(nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Vec<LintIssue>;
}
```

**검사 규칙**:

| 규칙 | 설명 | 심각도 |
|------|------|--------|
| `dangling-edge` | 엣지의 source/target 노드가 존재하지 않음 | Error |
| `self-loop` | 노드가 자기 자신을 참조 | Warning |
| `orphan-node` | 어떤 엣지에도 연결되지 않은 노드 | Info |
| `confidence-mismatch` | EXTRACTED인데 score < 0.9 | Error |
| `missing-summary` | summary가 비어있음 | Warning |
| `duplicate-label` | 같은 label의 노드가 여러 개 | Info |
| `stale-experiment` | Crash 판정인데 AMBIGUOUS가 아닌 노드 | Warning |
| `circular-dependency` | A→B→C→A 순환 | Error |

### 6. 분석 오케스트레이터 (`analysis.rs`)

```rust
pub struct CopulaAnalyzer {
    store: CopulaStore,
}

pub struct AnalysisReport {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub communities: usize,
    pub gaps: Vec<KnowledgeGap>,
    pub surprising: Vec<SurprisingConnection>,
    pub god_nodes: Vec<GodNode>,
    pub lint_issues: Vec<LintIssue>,
    pub health_score: f64,     // 0.0 ~ 1.0
}

impl CopulaAnalyzer {
    pub fn new(store: CopulaStore) -> Self;

    /// 전체 분석 리포트
    pub async fn analyze(&self) -> Result<AnalysisReport, String>;

    /// 공백만
    pub async fn gaps(&self) -> Result<Vec<KnowledgeGap>, String>;

    /// 예상치 못한 연결만
    pub async fn surprising(&self) -> Result<Vec<SurprisingConnection>, String>;

    /// god-nodes만
    pub async fn god_nodes(&self, threshold: usize) -> Result<Vec<GodNode>, String>;

    /// lint만
    pub async fn lint(&self) -> Result<Vec<LintIssue>, String>;

    /// 건강 점수 계산
    ///
    /// = 1.0 - (critical_gaps * 0.1 + errors * 0.05 + warnings * 0.01)
    /// (최소 0.0)
    pub fn calculate_health(report: &AnalysisReport) -> f64;
}
```

---

## CLI 명령어

```bash
# 전체 분석 리포트
gido copula analyze

# 개별 분석
gido copula gaps                  # 지식 공백만
gido copula surprising            # 예상치 못한 연결만
gido copula god-nodes             # 과도한 의존성만
gido copula lint                  # 일관성 검사만

# 신뢰도 재검증
gido copula verify                # 전체 재검증
```

---

## 수용 기준

- [ ] `copula gaps` — 매핑 없는 스펙 1개 이상 감지 (해당 조건 시)
- [ ] `copula surprising` — 크로스 커뮤니티 엣지 1개 이상 감지 (해당 조건 시)
- [ ] `copula god-nodes` — incoming >= 5인 노드 감지
- [ ] `copula lint` — dangling edge, orphan node 등 감지
- [ ] `copula analyze` — 전체 리포트 + health_score 출력
- [ ] 빈 그래프에서 → 에러 없이 빈 결과
- [ ] health_score 범위 [0.0, 1.0]
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과

---

## 신뢰도 재검증 (`verify`)

```rust
impl CopulaAnalyzer {
    /// 모든 노드의 신뢰도 재검증
    ///
    /// EXTRACTED 노드:
    ///   - source 파일 존재 확인 → 없으면 INFERRED로 강등
    ///
    /// INFERRED 노드:
    ///   - 관련 엣지가 1개 이상인지 → 없으면 AMBIGUOUS로 강등
    ///
    /// AMBIGUOUS 노드:
    ///   - 90일+ 변경 없음 → 사용자 확인 요청 플래그
    pub async fn verify(&self) -> Result<VerificationReport, String>;
}
```
