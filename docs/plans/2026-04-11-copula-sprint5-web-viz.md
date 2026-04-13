# Copula Sprint 5: 웹 시각화 — 기본 렌더링

> **목표**: Copula 지식 그래프를 웹 대시보드에 시각화. REST API + React Flow 캔버스 + Dagre 레이아웃.
>
> **기간**: 2주 | **의존성**: S4 (export JSON) | **설계 참조**: [copula-design.md](./2026-04-11-gido-copula-design.md)
>
> **출처**: 아카이브 `knowledge-graph-sprint4-graph-visualization.md`에서 Copula 타입 체계에 맞게 변환.
> 인터랙션(Focus, Diff, 검색 하이라이트, 투어)은 **S5+**에서 구현.

---

## Phase 1: REST API 핸들러

### S5-01: `/api/copula` 엔드포인트

**파일**: `GIDO/src/commands/web/handlers/copula.rs` (신규)

```rust
/// GET /api/copula/graph          → 그래프 데이터 (nodes + edges + communities)
/// GET /api/copula/structure      → 트리 구조 요약
/// GET /api/copula/communities    → 커뮤니티 목록
/// GET /api/copula/search?q=JWT   → 검색 결과
/// GET /api/copula/gaps           → 지식 공백
/// GET /api/copula/analysis       → 분석 리포트
/// POST /api/copula/index         → 수동 인덱싱 트리거
/// GET /api/copula/health         → 건강 점수
```

#### 응답 스키마

```rust
#[derive(Serialize)]
struct GraphResponse {
    nodes: Vec<NodeResponse>,
    edges: Vec<EdgeResponse>,
    communities: Vec<CommunityResponse>,
    health_score: f64,
    stats: GraphStats,
}

#[derive(Serialize)]
struct NodeResponse {
    id: String,           // "gido://copula/spec/G-SFR-AUTH-001"
    label: String,
    node_type: String,    // "Spec" | "Decision" | "Experiment" | ...
    confidence: String,   // "Extracted" | "Inferred" | "Ambiguous"
    confidence_score: f64,
    tier: Option<String>,
    community: Option<String>,
    summary: String,
    source: String,
}

#[derive(Serialize)]
struct EdgeResponse {
    id: String,
    source: String,
    target: String,
    edge_type: String,    // "DependsOn" | "Implements" | ...
    confidence: String,
    evidence: Option<String>,
}

#[derive(Serialize)]
struct CommunityResponse {
    id: String,
    label: String,
    node_count: usize,
    cohesion: f64,
    node_ids: Vec<String>,
}
```

### S5-02: 라우터 등록

`GIDO/src/commands/web/mod.rs`에 `/api/copula` 라우트 그룹 추가:

```rust
// build_router() 내부
let copula_router = Router::new()
    .route("/graph", get(copula::get_graph))
    .route("/structure", get(copula::get_structure))
    .route("/communities", get(copula::get_communities))
    .route("/search", get(copula::search))
    .route("/gaps", get(copula::get_gaps))
    .route("/analysis", get(copula::get_analysis))
    .route("/index", post(copula::trigger_index))
    .route("/health", get(copula::get_health));

let app = Router::new()
    // ... 기존 라우트 ...
    .nest("/api/copula", copula_router);
```

---

## Phase 2: React Flow 캔버스

### S5-03: 의존성 추가

```bash
cd GIDO/web
pnpm add @xyflow/react @dagrejs/dagre zustand
```

### S5-04: Zustand 스토어

**파일**: `GIDO/web/src/stores/copulaStore.ts` (신규)

```typescript
interface CopulaState {
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  communities: Community[];
  healthScore: number;
  isLoading: boolean;
  filters: {
    nodeTypes: Set<string>;    // 활성 노드 타입
    tiers: Set<string>;        // 활성 티어
    confidenceMin: number;     // 최소 신뢰도
  };

  fetchGraph: () => Promise<void>;
  setFilter: (key: string, value: any) => void;
  getFilteredNodes: () => CopulaNode[];
  getFilteredEdges: () => CopulaEdge[];
}
```

### S5-05: CopulaGraph 메인 컴포넌트

**파일**: `GIDO/web/src/components/copula/CopulaGraph.tsx` (신규)

```tsx
export function CopulaGraph() {
  const { getFilteredNodes, getFilteredEdges, isLoading } = useCopulaStore();
  const [rfNodes, setRfNodes] = useNodesState([]);
  const [rfEdges, setRfEdges] = useEdgesState([]);

  // Dagre 자동 레이아웃
  useEffect(() => {
    const filtered = {
      nodes: getFilteredNodes(),
      edges: getFilteredEdges(),
    };
    const layouted = applyDagreLayout(filtered, "TB");
    setRfNodes(layouted.nodes);
    setRfEdges(layouted.edges);
  }, [getFilteredNodes, getFilteredEdges]);

  if (isLoading) return <CopulaSkeleton />;

  return (
    <ReactFlow
      nodes={rfNodes}
      edges={rfEdges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      fitView
      minZoom={0.1}
      maxZoom={2}
    >
      <Background />
      <Controls />
      <MiniMap
        nodeColor={(n) => tierColors[n.data?.tier] || typeColors[n.data?.nodeType] || "#6b7280"}
        maskColor="rgba(0,0,0,0.3)"
      />
    </ReactFlow>
  );
}
```

### S5-06: 커스텀 노드 (Copula NodeType 매핑)

**파일**: `GIDO/web/src/components/copula/nodes/` (신규 9개)

노드 타입별 시각적 구분:

| NodeType | 색상 | 아이콘 | 크기 | 설명 |
|----------|------|--------|------|------|
| `Spec` | `#3b82f6` 파랑 | 📋 | 보통 | 티어 배지 + ID 라벨 |
| `Decision` | `#8b5cf6` 보라 | 🔀 | 보통 | 결정 내용 요약 |
| `Experiment` | `#22c55e` 초록 | 🧪 | 작음 | Keep/Discard 배지 |
| `Pattern` | `#eab308` 노랑 | 🔁 | 작음 | 도메인 태그 |
| `Rule` | `#ef4444` 빨강 | ⚖️ | 작음 | 규칙 ID |
| `Bug` | `#f97316` 주황 | 🐛 | 작음 | 에러 타입 |
| `Metric` | `#06b6d4` 시안 | 📊 | 작음 | 수치 표시 |
| `Concept` | `#6b7280` 회색 | 💡 | 작음 | 개념명 |
| `Code` | `#374151` 짙은회 | 📄 | 보통 | 파일 경로 + 함수명 |

티어별 추가 색상 (Spec 노드에 한함):

```typescript
const tierColors: Record<string, string> = {
  mvp:     "#22c55e",  // 초록
  core:    "#3b82f6",  // 파랑
  product: "#eab308",  // 노랑
  rfp:     "#ef4444",  // 빨강
};
```

### S5-07: 커스텀 엣지

**파일**: `GIDO/web/src/components/copula/edges/CopulaEdge.tsx` (신규)

| EdgeType | 색상 | 선 스타일 | 라벨 |
|----------|------|----------|------|
| `DependsOn` | `#a855f7` 보라 | 점선 | "depends" |
| `Implements` | `#22c55e` 초록 | 실선 | "implements" |
| `DerivedFrom` | `#6b7280` 회색 | 얇은 실선 | "derived" |
| `Contradicts` | `#ef4444` 빨강 | 굵은 실선 | "contradicts" |
| `Supersedes` | `#f97316` 주황 | 실선 | "supersedes" |
| `ValidatedBy` | `#22c55e` 초록 | 실선 | "validated" |
| `InvalidatedBy` | `#ef4444` 빨강 | 굵은 점선 | "invalidated" |
| `RelatedTo` | `#6b7280` 회색 | 점선 | (라벨 없음) |

Confidence별 엣지 굵기:
- `Extracted` (1.0): 3px
- `Inferred` (0.4-0.9): 2px
- `Ambiguous` (0.1-0.3): 1px 점선

### S5-08: Dagre 레이아웃

**파일**: `GIDO/web/src/components/copula/layout.ts` (신규)

```typescript
import dagre from "@dagrejs/dagre";
import type { Node, Edge } from "@xyflow/react";

export function applyDagreLayout(
  graph: { nodes: CopulaNode[]; edges: CopulaEdge[] },
  direction: "TB" | "LR" = "TB"
): { nodes: Node[]; edges: Edge[] } {
  const g = new dagre.graphlib.Graph();
  g.setDefaultEdgeLabel(() => ({}));
  g.setGraph({ rankdir: direction, nodesep: 50, ranksep: 80 });

  // 노드를 Dagre에 추가
  for (const node of graph.nodes) {
    g.setNode(node.id, {
      width: NODE_WIDTH[node.nodeType] || 180,
      height: NODE_HEIGHT[node.nodeType] || 60,
    });
  }

  // 엣지를 Dagre에 추가
  for (const edge of graph.edges) {
    g.setEdge(edge.source, edge.target);
  }

  dagre.layout(g);

  // React Flow 노드로 변환
  const rfNodes = graph.nodes.map((node) => ({
    id: node.id,
    type: node.nodeType.toLowerCase(), // "Spec" → "spec"
    position: { x: g.node(node.id).x, y: g.node(node.id).y },
    data: node,
  }));

  const rfEdges = graph.edges.map((edge) => ({
    id: edge.id,
    source: edge.source,
    target: edge.target,
    type: "copula",
    data: edge,
    animated: edge.edgeType === "ValidatedBy",
  }));

  return { nodes: rfNodes, edges: rfEdges };
}
```

### S5-09: 필터 패널

**파일**: `GIDO/web/src/components/copula/FilterPanel.tsx` (신규)

```tsx
export function FilterPanel() {
  const { filters, setFilter } = useCopulaStore();

  return (
    <div className="absolute top-4 left-4 z-10 bg-white rounded-lg shadow-lg p-4 w-64">
      <h3>노드 타입</h3>
      {NODE_TYPES.map((type) => (
        <label key={type} className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={filters.nodeTypes.has(type)}
            onChange={() => toggleNodeType(type)}
          />
          <span style={{ color: typeColors[type] }}>{typeIcons[type]} {type}</span>
        </label>
      ))}

      <h3 className="mt-3">티어</h3>
      {TIERS.map((tier) => (
        <label key={tier} className="flex items-center gap-2">
          <input type="checkbox" checked={filters.tiers.has(tier)} ... />
          <TierBadge tier={tier} />
        </label>
      ))}

      <h3 className="mt-3">최소 신뢰도</h3>
      <input type="range" min={0} max={1} step={0.1} value={filters.confidenceMin} ... />
    </div>
  );
}
```

### S5-10: CopulaPage 라우트

**파일**: `GIDO/web/src/pages/CopulaPage.tsx` (신규)

```tsx
export default function CopulaPage() {
  return (
    <div className="h-[calc(100vh-4rem)] relative">
      <FilterPanel />
      <CopulaGraph />
      <HealthScoreWidget />     {/* 우측 상단 건강 점수 */}
      <CommunityLegend />        {/* 좌측 하단 커뮤니티 범례 */}
    </div>
  );
}
```

**라우트 등록** (`App.tsx` 또는 라우터 설정):

```tsx
<Route path="/copula" element={<CopulaPage />} />
```

**사이드바 메뉴 추가** (`Sidebar.tsx`):

```tsx
<NavLink to="/copula">
  <NetworkIcon /> 지식 그래프
</NavLink>
```

---

## 줌 적응형 레벨 오브 디테일

| 줌 레벨 | 표시 내용 |
|----------|----------|
| `< 0.3` | 노드 ID만 (색상 원 + ID 텍스트) |
| `0.3 - 0.7` | ID + 아이콘 + 라벨 첫 20자 |
| `> 0.7` | ID + 전체 라벨 + 티어 배지 + 신뢰도 바 |

---

## 수용 기준

- [ ] `GET /api/copula/graph` → nodes + edges + communities JSON 반환
- [ ] `GET /api/copula/search?q=JWT` → 검색 결과 반환
- [ ] `POST /api/copula/index` → 인덱싱 트리거
- [ ] React Flow 캔버스에 그래프 렌더링 성공
- [ ] 노드 타입별 색상/아이콘 정상 표시 (9종)
- [ ] 엣지 타입별 선 스타일 정상 표시 (8종)
- [ ] Dagre 레이아웃 자동 배치
- [ ] 필터 패널: 노드 타입 토글 정상
- [ ] 필터 패널: 티어 필터 정상
- [ ] 필터 패널: 신뢰도 슬라이더 정상
- [ ] 미니맵 표시
- [ ] 노드 100개 이상에서 렌더링 지연 < 2초
- [ ] `npm run build` 성공
- [ ] `cargo test` 전체 통과

---

## 파일 구조

```
GIDO/
├── src/commands/web/handlers/
│   └── copula.rs                    # ★ REST API 핸들러
├── src/commands/web/mod.rs          # 라우터 수정 (copula 라우트 추가)
└── web/src/
    ├── components/copula/
    │   ├── CopulaGraph.tsx          # ★ 메인 캔버스
    │   ├── FilterPanel.tsx          # ★ 필터 패널
    │   ├── HealthScoreWidget.tsx    # 건강 점수 위젯
    │   ├── CommunityLegend.tsx      # 커뮤니티 범례
    │   ├── CopulaSkeleton.tsx       # 로딩 스켈레톤
    │   ├── nodes/                   # ★ 커스텀 노드
    │   │   ├── SpecNode.tsx
    │   │   ├── DecisionNode.tsx
    │   │   ├── ExperimentNode.tsx
    │   │   ├── PatternNode.tsx
    │   │   ├── RuleNode.tsx
    │   │   ├── BugNode.tsx
    │   │   ├── MetricNode.tsx
    │   │   ├── ConceptNode.tsx
    │   │   └── CodeNode.tsx
    │   ├── edges/
    │   │   └── CopulaEdge.tsx       # ★ 커스텀 엣지
    │   ├── layout.ts                # ★ Dagre 레이아웃
    │   └── types.ts                 # TypeScript 타입 정의
    ├── pages/
    │   └── CopulaPage.tsx           # ★ /copula 라우트
    └── stores/
        └── copulaStore.ts           # ★ Zustand 스토어
```

---

## 의존성

- **선행**: S4 (export JSON으로 그래프 데이터 제공)
- **후속**: S5+ (Focus 모드, Diff 오버레이, 검색 하이라이트, 투어, 사이드바)
- **기술**: `@xyflow/react` (React Flow), `@dagrejs/dagre`, `zustand`
