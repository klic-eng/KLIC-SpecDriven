# Sprint 4: 지식 그래프 + 기본 웹 시각화

> **기간**: 3주 | **출처**: UA `graph-builder.ts`, dashboard (React Flow + Dagre + Zustand)
> **상태**: draft | **선행 조건**: Sprint 2 완료 (S3과 병렬 가능)
>
> **범위 참고**: 인터랙션(Focus 모드, Diff 오버레이, 투어 모드)은 **S4b**에서 구현.
> 이 스프린트는 "그래프 JSON 생성 + 기본 렌더링"에만 집중.

## 목표

스펙-코드 관계를 그래프로 구축하고 React Flow 기본 캔버스에 렌더링.
`gido analyze graph` CLI 명령어와 `/graph` 웹 페이지를 최소 동작 수준으로 구현.

## 출처 매핑

| GIDO 산출물 | UA 참조 | 차용 내용 |
|-------------|---------|----------|
| `graph/builder.rs` | `graph-builder.ts` | 스펙+매핑 → KnowledgeGraph 생성 |
| `GIDO/web/src/components/GraphView/` | `packages/dashboard/` | React Flow 캔버스, Dagre 레이아웃, 2단계 내비게이션 |
| `GIDO/web/src/stores/graphStore.ts` | `stores/useDashboardStore.ts` | Zustand 상태 관리 |

## Phase 1: 그래프 빌더

### S4-01: `knowledge_graph/builder.rs` 구현

**파일**: `GIDO/src/knowledge_graph/builder.rs` (신규)

> **참고**: `graph/`가 아닌 `knowledge_graph/` 모듈명 사용 (S0 결정, `analyzers/graph.rs` 충돌 방지)

UA `graph-builder.ts:GraphBuilder` 패턴:

```rust
pub struct GraphBuilder {
    specs_dir: PathBuf,
    mappings_dir: PathBuf,
    project_dir: PathBuf,
}

impl GraphBuilder {
    /// 스펙 파일 + 매핑 데이터 + 코드 분석 → KnowledgeGraph 생성
    pub async fn build(&self, llm: Option<&LlmClient>) -> Result<GidoKnowledgeGraph> {
        // 1. 스펙 파일 스캔 → SpecNode + RequirementNode 생성
        // 2. 매핑 데이터 로드 → implements/tested_by Edge 생성
        // 3. 코드 파일 스캔 (선택적 LLM) → CodeFileNode + CodeFunctionNode 생성
        // 4. 레이어 생성 (티어 기반 4개 + 아키텍처 레이어)
        // 5. 투어 생성 (Sprint 3의 tour_generator 활용)
        // 6. 정규화 + 검증 (Sprint 2의 normalize 활용)
    }
}
```

### S4-02: 노드 생성

```rust
/// 스펙 파일에서 노드 추출
fn extract_spec_nodes(spec_path: &Path, content: &str) -> Vec<GidoNode> {
    // 1. SpecNode: 파일 전체 (tier, status, spec_id)
    // 2. RequirementNode: 각 요구사항 라인 (G-SFR-AUTH-001 등)
    //    - EARS 패턴 파싱: "WHEN ... THEN ..." → summary
    //    - RFC 2119 키워드: MUST/SHOULD/MAY → complexity
}
```

### S4-03: 엣지 생성

```rust
/// 매핑 데이터에서 엣지 생성
///
/// **참고**: 실제 MappingEntry 구조체:
/// ```rust
/// pub struct MappingEntry {
///     pub files: Vec<String>,
///     pub functions: Vec<String>,
///     pub tests: Vec<String>,
///     pub quality_rules: Vec<String>,
/// }
/// ```
/// `coverage_score`과 `description` 필드가 없으,로,0.7 기본 가중치를 사용.
/// 매핑-코드 파일 수 비율로 가중치를 계산.
fn extract_edges_from_mappings(
    spec_id: &str,
    mapping: &MappingEntry,
) -> Vec<GidoEdge> {
    let mut edges = Vec::new();

    // files -> Implements 엣지 (가중치: 파일 수 기반)
    for file in &mapping.files {
        edges.push(GidoEdge {
            source: spec_id.to_string(),
            target: file.clone(),
            edge_type: GidoEdgeType::Implements,
            direction: Direction::Forward,
            weight: 1.0 / mapping.files.len().max(1) as f64,
            description: None,
        });
    }

    // functions -> Implements 엣지
    for func in &mapping.functions {
        edges.push(GidoEdge {
            source: spec_id.to_string(),
            target: func.clone(),
            edge_type: GidoEdgeType::Implements,
            direction: Direction::Forward,
            weight: 0.8,
            description: None,
        });
    }

    // tests -> TestedBy 엣지
    for test in &mapping.tests {
        edges.push(GidoEdge {
            source: spec_id.to_string(),
            target: test.clone(),
            edge_type: GidoEdgeType::TestedBy,
            direction: Direction::Forward,
            weight: 1.0,
            description: None,
        });
    }

    edges
}
```

### S4-04: 레이어 생성

```rust
/// 티어 기반 4개 레이어 + 아키텍처 레이어
fn build_layers(
    nodes: &[GidoNode],
    arch_layers: &[GidoLayer],  // Sprint 3 결과
) -> Vec<GidoLayer> {
    let mut layers = vec![
        GidoLayer { id: "mvp".into(), name: "MVP".into(), description: "Must-have requirements".into(), node_ids: vec![] },
        GidoLayer { id: "core".into(), name: "Core".into(), description: "First release".into(), node_ids: vec![] },
        GidoLayer { id: "product".into(), name: "Product".into(), description: "Future releases".into(), node_ids: vec![] },
        GidoLayer { id: "rfp".into(), name: "RFP".into(), description: "Under consideration".into(), node_ids: vec![] },
    ];
    // 노드의 tier 필드에 따라 레이어에 할당
    // 아키텍처 레이어는 별도 추가 (코드 노드만)
}
```

### S4-05: `gido analyze graph` 명령어

```rust
/// 지식 그래프 생성 + 저장
pub async fn handle_analyze_graph(project_dir: &Path) -> Result<()> {
    let graph = GraphBuilder::new(project_dir).build(None).await?;
    let output = project_dir.join(".gido").join("data").join("knowledge-graph.json");
    fs::write(&output, serde_json::to_string_pretty(&graph)?)?;
    Ok(())
}
```

## Phase 2: React Flow 대시보드

### S4-06: React Flow 의존성 추가

```bash
cd GIDO/web
pnpm add @xyflow/react @dagrejs/dagre
```

### S4-07: GraphView 컴포넌트

**파일**: `GIDO/web/src/components/graph/GraphView.tsx` (신규)

UA `packages/dashboard/src/components/GraphCanvas.tsx` 패턴:

```tsx
export function GraphView() {
  const [nodes, setNodes] = useNodesState([]);
  const [edges, setEdges] = useEdgesState([]);
  const { navigationLevel, activeLayerId } = useGraphStore();

  // Dagre 자동 레이아웃 적용
  const layouted = useMemo(() => applyDagreLayout(nodes, edges, "TB"), [nodes, edges]);

  return (
    <ReactFlow
      nodes={layouted.nodes}
      edges={layouted.edges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      fitView
    >
      <Background />
      <Controls />
    </ReactFlow>
  );
}
```

### S4-08: CustomNode 컴포넌트

```tsx
// 노드 타입별 시각적 구분
const nodeTypes = {
  spec: SpecNode,           // 파란색 카드, 티어 배지
  requirement: ReqNode,     // 작은 카드, ID 뱃지 (G-SFR-AUTH-001)
  codeFile: CodeFileNode,   // 회색 카드, 파일 아이콘
  codeFunction: FuncNode,   // 작은 카드, 함수명
  test: TestNode,           // 초록색 카드, 테스트 아이콘
  config: ConfigNode,       // 노란색 카드, 설정 아이콘
};

// 티어별 색상
const tierColors = {
  mvp: "#22c55e",     // 초록
  core: "#3b82f6",    // 파랑
  product: "#eab308", // 노랑
  rfp: "#ef4444",     // 빨강
};
```

### S4-09: CustomEdge 컴포넌트

```tsx
// 엣지 타입별 색상 + 라벨
const edgeTypeStyles = {
  implements: { color: "#22c55e", label: "implements" },    // 초록 실선
  testedBy: { color: "#3b82f6", label: "tests" },           // 파랑 실선
  dependsOn: { color: "#a855f7", label: "depends" },        // 보라 점선
  violates: { color: "#ef4444", label: "violates" },        // 빨강 굵은선
  covers: { color: "#06b6d4", label: "covers" },            // 시안 실선
  tierGroups: { color: "#6b7280", label: "same tier" },     // 회색 점선
};
```

### S4-10: 2단계 내비게이션

UA 패턴: Overview (클러스터) → Detail (개별 노드)

```tsx
// Overview 레벨: 각 Layer를 하나의 큰 클러스터 노드로 축약
// 클러스터 간 엣지: aggregateLayerEdges()로 집계 (엣지 개수 + 타입)
// 클릭 → 해당 레이어로 drill-in

// Detail 레벨: 레이어 내 개별 노드 표시
// contains 엣지를 통해 하위 노드 자동 확장
// Portal 노드: 다른 레이어와의 연결을 점선으로 표현
```

### S4-11: Focus 모드

UA 패턴: 특정 노드의 1-hop neighborhood만 격리 표시

```tsx
function useFocusMode(centerNodeId: string | null) {
  // 1. center 노드 + 1-hop 연결 노드만 필터
  // 2. 나머지 노드 opacity 20% (faded)
  // 3. 연결 엣지만 표시
  // 4. 뒤로 가기 스택 (최대 50)
}
```

## Phase 3: 기본 인터랙션 (S4b로 이동된 항목은 제외)

> **참고**: Focus 모드, Diff 오버레이, 검색 하이라이트, 투어 모드, 사이드바는
> 모두 **S4b 스프린트**에서 구현. S4에서는 아래 최소 기능만 포함.

### S4-12: 노드 타입 필터 (최소)

```tsx
// 4개 카테고리 체크박스 (S4b에서 6개로 확장)
const nodeCategories = {
  spec: { types: ["spec", "requirement"], color: "blue" },
  code: { types: ["codeFile", "codeFunction"], color: "gray" },
  test: { types: ["test"], color: "green" },
  config: { types: ["config"], color: "yellow" },
};
```

### S4-13~S4-16: → S4b로 이동

다음 항목은 `2026-04-04-knowledge-graph-sprint4b-interaction.md`에서 구현:
- Diff 오버레이 (S4-13)
- 검색 + 하이라이트 (S4-14)
- 투어 모드 (S4-15)
- 사이드바 상세 정보 (S4-16)

## 검증 기준

- [ ] `gido analyze graph`로 GIDO 프로젝트 자체에서 그래프 생성 성공
- [ ] 생성된 JSON이 Sprint 0 스키마 검증 통과 (validateGraph success)
- [ ] React Flow 캔버스에 기본 그래프 렌더링 성공 (노드+엣지 표시)
- [ ] 노드 100개 이상에서 렌더링 지연 < 2초
- [ ] Overview ↔ Detail 2단계 전환 동작
- [ ] 노드 타입 필터 4개 카테고리 토글 정상
- [ ] `npm run build` 성공 (Vite 프로덕션 빌드)
- [ ] **S4b로 이동**: Focus 모드, Diff 오버레이, 검색 하이라이트, 투어, 사이드바

## 의존성

- **선행**: Sprint 2 (정규화, 스키마 검증). Sprint 3은 병렬 진행 가능 (레이어/투어 없이도 기본 그래프 빌드 가능)
- **후속**: Sprint 4b (인터랙션), Sprint 5 (도메인 뷰), Sprint 6 (파이프라인)

## 파일 구조

```
GIDO/
├── src/knowledge_graph/        # graph/ 아님 — 기존 analyzers/graph.rs와 충돌 방지
│   ├── mod.rs
│   ├── types.rs          # Sprint 0
│   ├── schema.rs         # Sprint 0
│   ├── normalize.rs      # Sprint 2
│   └── builder.rs        # ★ Sprint 4
└── web/src/
    ├── components/graph/
    │   ├── GraphView.tsx         # ★ 메인 캔버스
    │   ├── nodes/                # ★ CustomNode 컴포넌트
    │   │   ├── SpecNode.tsx
    │   │   ├── ReqNode.tsx
    │   │   ├── CodeFileNode.tsx
    │   │   ├── FuncNode.tsx
    │   │   ├── TestNode.tsx
    │   │   └── ConfigNode.tsx
    │   ├── edges/                # ★ CustomEdge 컴포넌트
    │   │   └── GidoEdge.tsx
    │   ├── layout.ts             # ★ Dagre 레이아웃 유틸
    │   └── hooks/                # ★ Custom hooks (S4b hooks은 S4b에서 추가)
    │       └── useGraphStore.ts
    ├── pages/
    │   └── GraphPage.tsx         # ★ 그래프 페이지 라우트
    └── stores/
        └── graphStore.ts         # ★ Zustand store
```
