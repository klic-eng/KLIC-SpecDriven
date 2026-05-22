# Copula Sprint 4: Persistence & Integration

> **목표**: Auto-context injection, MUSE/Sponte 자동 인덱싱, 내보내기, 시간별 변화 추적

**기간**: 1.5주 | **의존성**: S2 + S3 | **설계 참조**: [copula-design.md §5-6](./2026-04-11-gido-copula-design.md)

---

## 산출물

### 1. 모듈 구조

```
GIDO/src/muse/copula/
├── (S0-S3 파일들)
├── injection.rs       # Auto-context injection (hooks 연동)
├── pipeline.rs        # MUSE/Sponte 이벤트 → Copula 자동 인덱싱
├── export.rs          # Obsidian / HTML / JSON 내보내기
├── diff.rs            # 시간별 지식 변화 추적
└── snapshot.rs        # 그래프 스냅샷 관리
```

### 2. Auto-Context Injection (`injection.rs`)

MindVault의 핵심 기능을 GIDO hooks로 구현:

```rust
pub struct ContextInjector {
    search: CopulaSearch,
}

pub struct InjectionResult {
    pub query: String,
    pub context: String,         // 주입할 컨텍스트
    pub tokens: usize,
    pub matched_nodes: usize,
}

impl ContextInjector {
    pub fn new(search: CopulaSearch) -> Self;

    /// 사용자 메시지에서 컨텍스트 추출
    ///
    /// 스킵 조건:
    /// - 10자 미만 메시지
    /// - / 명령어로 시작
    /// - 5초 타임아웃 초과
    ///
    /// 처리:
    /// 1. 메시지에서 키워드 추출
    /// 2. CopulaSearch로 관련 지식 검색
    /// 3. <copula-context> 태그로 감싸서 반환
    pub async fn inject(&self, user_message: &str) -> Result<Option<InjectionResult>, String>;
}
```

**hooks 통합** (`commands/hooks.rs` 수정):

```rust
// handle_pre_tool() 또는 새로운 hook 이벤트에서
fn handle_copula_injection(user_message: &str) -> TriggerOutput {
    let injector = ContextInjector::new(/* ... */);
    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        if let Ok(Some(result)) = rt.block_on(injector.inject(user_message)) {
            return TriggerOutput::allow(Some(result.context));
        }
    }
    TriggerOutput::empty()
}
```

**주입 포맷**:
```xml
<copula-context>
## 관련 지식 (자동 검색)

### 인증 커뮤니티
- G-SFR-AUTH-001: JWT 토큰 발급 (EXTRACTED, MVP)
- 만료시간 15분 실험 결과 (Keep)
- 알려진 이슈: 리프레시 경쟁상태

출처: Copula 지식 그래프 (신뢰도 ≥ 0.6)
</copula-context>
```

### 3. MUSE 파이프라인 연동 (`pipeline.rs`)

기존 `LearningPipeline`에 Copula 이벤트 추가:

```rust
/// Copula가 구독하는 MUSE 이벤트
pub enum CopulaEvent {
    /// 패턴 감지 → pattern 노드 생성
    PatternDetected { id: String, description: String, confidence: f64 },
    /// 벨리프 업데이트 → experiment 노드 업데이트
    BeliefUpdated { fact: String, source: String },
    /// 에러 관찰 → bug 노드 생성
    ErrorObserved { error_type: String, file_path: Option<String> },
    /// 스킬 진화 → decision 노드 생성
    SkillEvolved { name: String, domain: String, confidence: f64 },
}

pub struct CopulaPipeline {
    store: CopulaStore,
    indexer: CopulaIndexer,
}

impl CopulaPipeline {
    pub fn new() -> Result<Self, String>;

    /// MUSE 이벤트 처리
    pub async fn process(&self, event: CopulaEvent) -> Result<(), String>;
}
```

**기존 pipeline.rs 통합**:

```rust
// LearningPipeline::process_event()에 Copula 호출 추가
match event {
    LearningEvent::PatternDetected(info) => {
        // 기존 처리...
        // Copula에도 전달
        if let Ok(cp) = CopulaPipeline::new() {
            let _ = cp.process(CopulaEvent::PatternDetected { ... }).await;
        }
    }
    // ...
}
```

### 4. Sponte 연동

Sponte 실험 루프 완료 시 자동으로 Copula에 인덱싱:

```rust
/// Sponte 실험 결과 → Copula 노드/엣지
pub async fn index_experiment_result(
    store: &CopulaStore,
    outcome: &ExperimentOutcome,
) -> Result<(), String> {
    let node = CopulaNode {
        id: format!("gido://copula/experiment/R{}-{}", outcome.round, outcome.track),
        label: format!("R{}: {}", outcome.round, &outcome.hypothesis),
        node_type: NodeType::Experiment,
        confidence: match outcome.verdict.as_str() {
            "keep" => Confidence::Extracted,     // 실험으로 검증
            "discard" => Confidence::Extracted,  // 실험으로 기각
            "crash" => Confidence::Ambiguous,    // 불확실
            _ => Confidence::Inferred,
        },
        // ...
    };
    store.add_node(&node).await?;

    // Keep/Discard → validated_by/invalidated_by 엣지
    // (관련 spec 노드가 있으면)
    Ok(())
}
```

### 5. 내보내기 (`export.rs`)

```rust
#[derive(Debug, Clone)]
pub enum ExportFormat {
    Obsidian,     // .md 위키
    Html,         // vis.js 인터랙티브 그래프
    Json,         // graph.json
}

pub struct CopulaExporter {
    store: CopulaStore,
    communities: Vec<Community>,
    trees: HashMap<String, CommunityTree>,
}

impl CopulaExporter {
    pub fn new(search: &CopulaSearch) -> Self;

    /// 지식 그래프 내보내기
    pub async fn export(&self, format: ExportFormat, output_dir: &Path) -> Result<(), String>;
}
```

#### Obsidian 출력

```
.gido/copula/wiki/
├── INDEX.md              # 전체 커뮤니티 목록 + 링크
├── auth-community.md     # 인증 커뮤니티 위키
├── payment-community.md  # 결제 커뮤니티 위키
└── _concepts.json        # 개념 노드 메타데이터
```

```markdown
# 인증 (Authentication)

## 스펙 요구사항
- [[G-SFR-AUTH-001]] JWT 토큰 발급 (MVP) `EXTRACTED`
- [[G-SFR-AUTH-003]] 만료 처리 (Core) `INFERRED`

## 구현 결정
- OAuth2 선택 이유
- JWT vs Session 비교

## 실험 결과
- ✅ 만료시간 15분 (Keep)
- ❌ 리프레시 경쟁상태 (Fix)

## 알려진 함정
- ⚠️ 토큰 롤오버 edge case
```

#### HTML 출력

vis.js 기반 인터랙티브 그래프:
- 노드: 타입별 색상 (spec=파랑, experiment=초록, pattern=노랑)
- 엣지: confidence별 굵기 (EXTRACTED=굵게, AMBIGUOUS=점선)
- 커뮤니티: 배경 영역으로 표시
- 클릭 → 노드 상세 정보 패널

#### JSON 출력

```json
{
  "metadata": { "exported_at": "...", "node_count": 42, "edge_count": 18 },
  "nodes": [...],
  "edges": [...],
  "communities": {...}
}
```

### 6. 시간별 변화 추적 (`diff.rs` + `snapshot.rs`)

```rust
pub struct SnapshotManager {
    snapshot_dir: PathBuf,  // .gido/copula/snapshots/ (gido_paths 해석)
}

impl SnapshotManager {
    /// 현재 그래프 상태 스냅샷 저장
    pub async fn save_snapshot(&self, nodes: &[CopulaNode], edges: &[CopulaEdge]) -> Result<(), String>;

    /// 최근 N개 스냅샷 목록
    pub fn list_snapshots(&self, limit: usize) -> Vec<PathBuf>;

    /// 두 스냅샷 간 diff
    pub fn diff(&self, before: &Path, after: &Path) -> GraphDiff;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphDiff {
    pub nodes_added: Vec<CopulaNode>,
    pub nodes_removed: Vec<String>,       // node IDs
    pub nodes_updated: Vec<NodeDiff>,
    pub edges_added: Vec<CopulaEdge>,
    pub edges_removed: Vec<String>,       // edge IDs
    pub community_changes: Vec<CommunityChange>,
    pub health_delta: f64,                // health score 변화
}

pub struct NodeDiff {
    pub node_id: String,
    pub field: String,           // "confidence", "summary", ...
    pub before: String,
    pub after: String,
}

pub struct CommunityChange {
    pub community_id: String,
    pub change_type: String,     // "created", "merged", "split", "grown", "shrunk"
    pub node_count_delta: i32,
}
```

---

## CLI 명령어

```bash
# 내보내기
gido copula export --obsidian       # Obsidian 위키
gido copula export --html           # vis.js HTML
gido copula export --json           # graph.json

# 변화 추적
gido copula diff                    # 최근 스냅샷 vs 현재
gido copula diff --before 2026-04-10 --after 2026-04-11

# 개념 설명
gido copula explain "G-SFR-AUTH-001"  # 노드 + 관련 지식 요약
```

---

## 스킬 연동

| 스킬 | Copula 연동 | 구현 위치 |
|------|-----------|----------|
| `gido:code:ship` Step 1 | Copula 스펙 준수 검사 | skill 로드 시 |
| `gido:spec:interview` | 인터뷰 결과 → decision 노드 | interview 완료 시 |
| `gido:analyze:review` | 주간 리뷰에 Copula diff 포함 | review 실행 시 |
| `gido:spec:sync` | 코드 변경 → implements 엣지 업데이트 | sync 실행 시 |
| `gido:verify` | 검증 전 Copula 관련 지식 자동 조회 | verify 실행 시 |

---

## 수용 기준

- [ ] Auto-context injection: 10자+ 메시지에 관련 지식 주입
- [ ] 스킵 조건: 10자 미만, / 명령어 → 주입 안 함
- [ ] MUSE PatternDetected 이벤트 → Copula pattern 노드 자동 생성
- [ ] Sponte Keep 결과 → validated_by 엣지 자동 생성
- [ ] `copula export --obsidian` → INDEX.md + 커뮤니티별 .md 생성
- [ ] `copula export --json` → graph.json 생성
- [ ] `copula export --html` → vis.js HTML 생성
- [ ] `copula diff` — 스냅샷 간 노드/엣지 변화 출력
- [ ] 스냅샷 자동 생성 (index 실행 시)
- [ ] `copula explain "G-SFR-AUTH-001"` → 노드 + 관련 지식 요약

**참고**: `gido copula verify` (신뢰도 재검증)는 S3에서 구현됩니다.
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과

---

## `.gido/copula/` 최종 구조 (경로는 gido_paths 해석 따름)

```
.gido/copula/
├── manifest.json          # SHA256 캐시 + 인덱싱 통계
├── communities.json       # 감지된 커뮤니티 목록
├── graph.json             # 전체 그래프 (export --json)
├── graph.html             # vis.js 시각화 (export --html)
├── trees/                 # PageIndex 트리
│   ├── auth.json
│   └── payment.json
├── snapshots/             # 시간별 스냅샷
│   ├── 2026-04-11.json
│   └── 2026-04-10.json
└── wiki/                  # Obsidian 위키 (export --obsidian)
    ├── INDEX.md
    ├── auth-community.md
    └── _concepts.json
```
