# Sprint 3: 아키텍처 감지 + 투어 생성 + Diff 분석

> **기간**: 2주 | **출처**: UA `layer-detector.ts`, `tour-generator.ts`, `understand-diff` skill
> **상태**: draft | **선행 조건**: Sprint 2 완료
>
> **범위 축소**: LLM 동적 레이어(S3-02)는 제외. 10개 휴리스틱 레이어만 구현.
> 이유: 2주 압축을 위해 휴리스틱 커버리지(80%+)만으로 충분.
>
> **v2 전제조건** (2026-04-05): S0에서 `commands/analyze.rs` → `commands/analyze/` 디렉토리
> 리팩토링이 완료되어야 S3+S4 병렬 진행 가능.

## 목표

1. 프로젝트 디렉토리 구조에서 아키텍처 레이어 자동 감지 (**휴리스틱만**)
2. 의존성 기반 프로젝트 온보딩 투어 자동 생성
3. git diff 기반 영향 분석 (1-hop 서브그래프)

## 출처 매핑

| GIDO 산출물 | UA 참조 | 차용 내용 |
|-------------|---------|----------|
| `analyzers/layer_detector.rs` | `layer-detector.ts` | 10개 휴리스틱 패턴 + LLM 동적 레이어 |
| `analyzers/tour_generator.rs` | `tour-generator.ts` | Kahn's algorithm 위상정렬 투어 |
| `commands/analyze.rs` (diff) | `understand-diff` skill | 1-hop subgraph 영향 분석 |

## Phase 1: 레이어 감지

### S3-01: 디렉토리 휴리스틱 패턴

**파일**: `GIDO/src/analyzers/layer_detector.rs` (신규)

UA `layer-detector.ts:detectLayers()`의 10개 휴리스틱을 Rust로 구현:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub dir_patterns: Vec<String>,
    pub priority: u32,  // 낮을수록 높은 우선순위
}

/// 10개 휴리스틱 레이어 규칙 (UA layer-detector.ts 기반)
pub fn default_layer_rules() -> Vec<LayerRule> {
    vec![
        LayerRule { id: "api".into(), name: "API Layer".into(), description: "HTTP endpoints".into(), dir_patterns: vec!["routes/".into(), "controllers/".into(), "handlers/".into(), "api/".into()], priority: 1 },
        LayerRule { id: "service".into(), name: "Service Layer".into(), description: "Business logic".into(), dir_patterns: vec!["services/".into(), "business/".into(), "domain/".into()], priority: 2 },
        LayerRule { id: "data".into(), name: "Data Layer".into(), description: "Database & data access".into(), dir_patterns: vec!["models/".into(), "repositories/".into(), "db/".into(), "migrations/".into()], priority: 3 },
        LayerRule { id: "ui".into(), name: "UI Layer".into(), description: "Frontend components".into(), dir_patterns: vec!["components/".into(), "pages/".into(), "views/".into(), "templates/".into()], priority: 4 },
        LayerRule { id: "middleware".into(), name: "Middleware".into(), description: "Request/response processing".into(), dir_patterns: vec!["middleware/".into(), "interceptors/".into(), "filters/".into()], priority: 5 },
        LayerRule { id: "external".into(), name: "External".into(), description: "Third-party integrations".into(), dir_patterns: vec!["clients/".into(), "adapters/".into(), "integrations/".into()], priority: 6 },
        LayerRule { id: "background".into(), name: "Background".into(), description: "Async workers & jobs".into(), dir_patterns: vec!["workers/".into(), "jobs/".into(), "tasks/".into(), "queues/".into()], priority: 7 },
        LayerRule { id: "utility".into(), name: "Utility".into(), description: "Shared utilities".into(), dir_patterns: vec!["utils/".into(), "helpers/".into(), "common/".into(), "shared/".into()], priority: 8 },
        LayerRule { id: "test".into(), name: "Test".into(), description: "Test files".into(), dir_patterns: vec!["tests/".into(), "__tests__/".into(), "spec/".into()], priority: 9 },
        LayerRule { id: "config".into(), name: "Configuration".into(), description: "Config files".into(), dir_patterns: vec!["config/".into(), "configs/".into(), "settings/".into()], priority: 10 },
    ]
}
```

### S3-02: LLM 동적 레이어 — **연기**

> **의사결정**: 2주 압축을 위해 LLM 동적 레이어는 구현하지 않음.
> 휴리스틱 매칭 안 된 파일은 "uncategorized" 레이어에 자동 할당.
> LLM 동적 레이어는 향후 별도 개선으로 진행.

```rust
/// 휴리스틱 미매칭 파일은 "uncategorized" 레이어에 할당
pub fn assign_unmatched_to_default(
    unmatched_files: &[String],
) -> GidoLayer {
    GidoLayer {
        id: "uncategorized".into(),
        name: "Uncategorized".into(),
        description: "Files not matched by heuristics".into(),
        node_ids: unmatched_files.to_vec(),
    }
}
```

### S3-03: 레이어-스펙 카테고리 연결

```rust
/// GIDO 요구사항 ID 체계와 레이어 자동 연결
pub fn map_layer_to_spec_categories(layer: &GidoLayer) -> Vec<String> {
    match layer.id.as_str() {
        "api" => vec!["G-SIR-API".into(), "G-BIR-API".into()],
        "data" => vec!["G-DAR".into()],
        "service" => vec!["G-SFR".into()],
        "middleware" => vec!["G-SER".into()],
        _ => vec![],
    }
}
```

### S3-04: `project status` 레이어 뷰

```rust
/// 레이어별 진행률 시각화 데이터
pub struct LayerStatus {
    pub layer: GidoLayer,
    pub total_specs: usize,
    pub implemented: usize,
    pub coverage_pct: f64,
}
```

## Phase 2: 프로젝트 투어

### S3-05: 위상정렬 기반 투어 생성

**파일**: `GIDO/src/analyzers/tour_generator.rs` (신규)

UA `tour-generator.ts:generateHeuristicTour()` 패턴:

```rust
/// Kahn's algorithm으로 의존성 순서 투어 생성 (LLM 없이)
pub fn generate_heuristic_tour(
    graph: &GidoKnowledgeGraph,
) -> Vec<TourStep> {
    // 1. 진입점 후보 식별 (indegree == 0)
    // 2. BFS로 그래프 순회
    // 3. BFS 깊이를 투어 스텝에 매핑
    //    Depth 0 → Step 1-2 (진입점)
    //    Depth 1 → Step 3-4 (직접 의존)
    //    Depth 2+ → Step 5+ (간접 의존)
    // 4. 레이어 정보가 있으면 계층별 그룹핑
    // 5. concept 노드를 마지막 단계로 배치
}
```

### S3-06: 티어 순서 투어

```rust
/// MVP → Core → Product → RFP 순서 스펙 안내
pub fn generate_tier_tour(specs: &[SpecInfo]) -> Vec<TourStep> {
    let tiers = vec![Tier::Mvp, Tier::Core, Tier::Product, Tier::Rfp];
    // 각 티어의 스펙을 순서대로 TourStep으로 변환
}
```

### S3-07: `languageLesson` 필드

UA의 `languageLesson` 패턴을 GIDO 컨텍스트에 적용:

```rust
pub struct TourStep {
    pub order: usize,
    pub title: String,
    pub description: String,
    pub node_ids: Vec<String>,
    pub lesson: Option<String>,  // "EARS 표기법: WHEN~THEN~ 패턴"
}
```

프로젝트 특화 패턴 설명 예시:
- GIDO 프로젝트: "이 프로젝트는 EARS + RFC 2119 표기법으로 요구사항을 명세합니다"
- React 프로젝트: "이 컴포넌트는 React Hooks 패턴을 사용합니다"

### S3-08: `gido onboard` 명령어

**파일**: `GIDO/src/commands/project/onboard.rs` (신규)

```rust
/// 신규 팀원 온보딩 가이드 생성
pub fn handle_onboard(project_dir: &Path) -> Result<OnboardGuide> {
    // 1. 지식 그래프 로드 (또는 생성)
    // 2. 휴리스틱 투어 생성
    // 3. 티어 투어 생성
    // 4. 합산하여 온보딩 가이드 구성
}
```

## Phase 3: Diff 영향 분석

### S3-09: 1-hop 서브그래프 추출

```rust
/// 특정 노드의 직접 연결 노드+엣지 추출
pub fn extract_one_hop_subgraph(
    graph: &GidoKnowledgeGraph,
    center_node_id: &str,
) -> GidoKnowledgeGraph {
    // 1. center 노드의 모든 엣지 수집
    // 2. 연결된 노드 ID 집합 구축
    // 3. 해당 노드+엣지만 필터링하여 새 그래프 생성
}
```

### S3-10: `analyze diff` 그래프 기반

```rust
/// git diff 기반 영향 분석
pub fn analyze_diff_impact(
    graph: &GidoKnowledgeGraph,
    changed_files: &[String],
) -> DiffImpactResult {
    // 1. 변경된 파일 노드 식별
    // 2. 각 변경 노드에서 1-hop 확장
    // 3. 영향받는 스펙 노드 수집
    // 4. 영향받는 테스트 노드 수집
    // 5. 결과 구조화
}

pub struct DiffImpactResult {
    pub changed_nodes: Vec<String>,
    pub affected_specs: Vec<String>,     // 영향받는 스펙 ID
    pub affected_tests: Vec<String>,     // 관련 테스트
    pub affected_layers: Vec<String>,    // 영향받는 레이어
    pub subgraph: GidoKnowledgeGraph,    // 1-hop 서브그래프
}
```

### S3-11: diff 결과 JSON 출력

```rust
/// 웹 대시보드 오버레이용 구조화 데이터
pub fn format_diff_for_dashboard(result: &DiffImpactResult) -> serde_json::Value {
    json!({
        "changed": result.changed_nodes,
        "affected_specs": result.affected_specs,
        "affected_tests": result.affected_tests,
        "subgraph": result.subgraph,
    })
}
```

## 검증 기준

- [ ] GIDO 프로젝트 자체에서 레이어 감지 정확도 80%+ (수동 검증, 휴리스틱만)
- [ ] 휴리스틱 매칭 안 되는 파일이 "uncategorized" 레이어에 자동 할당됨
- [ ] 투어 생성이 LLM 없이도 의미 있는 순서 제시 (의존성 역방향 0)
- [ ] 위상정렬 사이클 감지 시 에러가 아닌 경고 처리
- [ ] 티어 투어가 MVP → Core → Product → RFP 순서 유지
- [ ] diff 분석이 수동 검토 대비 놓치는 영향 0
- [ ] 1-hop 서브그래프가 항상 연결 그래프 (disconnected 0)
- [ ] **LLM 동적 레이어 미구현** — uncategorized 폴백으로 대체

## 의존성

- **선행**: Sprint 2 (정규화, 퍼지 검색)
- **후속**: Sprint 4 (그래프 빌더 + 웹 시각화)

## 기대 효과

| 기능 | 기존 | 개선 후 |
|------|------|---------|
| 프로젝트 이해 | README + 수동 탐색 | 자동 레이어 감지 + 투어 가이드 |
| 온보딩 | 없음 | `gido onboard`으로 5분 내 프로젝트 개요 |
| diff 분석 | 파일 목록만 | 1-hop 영향 범위 + 스펙/테스트 연동 |
