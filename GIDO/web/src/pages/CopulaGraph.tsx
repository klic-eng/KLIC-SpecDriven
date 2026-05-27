import { useEffect, useMemo, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import ReactFlow, { Background, Controls, MarkerType, MiniMap, type Edge, type Node } from "reactflow";
import "reactflow/dist/style.css";
import { Download, Filter, GitBranch, Layers, Plus, Save, Share2 } from "lucide-react";
import ForceGraph3D, { type ForceGraphMethods, type LinkObject, type NodeObject } from "react-force-graph-3d";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DonutChart } from "@/components/charts/DonutChart";
import { copulaApi, type CopulaNode, type GraphResponse } from "@/api/copula";
import { fetchApi } from "@/api/client";
import { formatPercent } from "@/lib/number-format";

const NODE_COLORS: Record<string, string> = {
  platform: "var(--brand-primary)",
  spec: "var(--brand-primary)",
  requirement: "var(--brand-accent)",
  code: "var(--status-success)",
  test: "var(--status-warning)",
  component: "var(--status-info)",
  document: "var(--text-muted)",
};

const TYPE_META: Record<string, { label: string; color: string; bg: string }> = {
  platform: { label: "Platform", color: "var(--brand-primary)", bg: "color-mix(in srgb, var(--brand-primary) 12%, transparent)" },
  spec: { label: "Spec", color: "var(--brand-primary)", bg: "color-mix(in srgb, var(--brand-primary) 10%, transparent)" },
  requirement: { label: "Requirement", color: "var(--brand-accent)", bg: "color-mix(in srgb, var(--brand-accent) 10%, transparent)" },
  component: { label: "Component", color: "var(--status-info)", bg: "color-mix(in srgb, var(--status-info) 10%, transparent)" },
  code: { label: "Code", color: "var(--status-success)", bg: "color-mix(in srgb, var(--status-success) 10%, transparent)" },
  test: { label: "Test", color: "var(--status-warning)", bg: "color-mix(in srgb, var(--status-warning) 12%, transparent)" },
  document: { label: "Document", color: "var(--text-muted)", bg: "color-mix(in srgb, var(--text-muted) 10%, transparent)" },
};

const TYPE_ORDER = ["platform", "spec", "requirement", "component", "code", "test", "document"];
const GROUP_WIDTH = 210;
const GROUP_GAP = 46;
const GROUP_PADDING_TOP = 54;
const NODE_HEIGHT = 46;
const NODE_GAP = 18;
const FORCE_GRAPH_HEIGHT = 520;

type CopulaGraphMode = "classified" | "large-graph" | "auto-orbit";

const GRAPH_MODES: { id: CopulaGraphMode; label: string; description: string }[] = [
  { id: "classified", label: "분류형", description: "현재 타입별 연결 맵" },
  { id: "large-graph", label: "Large Graph 3D", description: "react-force-graph large graph" },
  { id: "auto-orbit", label: "Auto Orbit 3D", description: "3D force + 자동 카메라 회전" },
];

interface ForceNode extends NodeObject {
  id: string;
  label: string;
  type: string;
  group: string;
  color: string;
  summary: string;
  confidence: number;
  val: number;
}

interface ForceLink extends LinkObject<ForceNode> {
  source: string | ForceNode;
  target: string | ForceNode;
  label: string;
  color: string;
  confidence: number;
}

const FALLBACK_GRAPH: GraphResponse = {
  nodes: [
    { id: "gido", label: "GIDO Platform", node_type: "platform", confidence: "high", confidence_score: 0.98, tier: "core", domain: "Platform", community: "core", summary: "AI-Native Development Platform 중심 지식 노드", source: "fallback" },
    { id: "spec-auth", label: "AUTH Spec", node_type: "spec", confidence: "high", confidence_score: 0.94, tier: "P0", domain: "Authentication", community: "auth", summary: "로그인/권한 스펙", source: "fallback" },
    { id: "req-login", label: "Login Requirement", node_type: "requirement", confidence: "high", confidence_score: 0.91, tier: "P0", domain: "Authentication", community: "auth", summary: "사용자 로그인 요구사항", source: "fallback" },
    { id: "code-auth", label: "auth.service.ts", node_type: "code", confidence: "medium", confidence_score: 0.86, tier: null, domain: "Backend", community: "auth", summary: "인증 서비스 구현", source: "fallback" },
    { id: "test-auth", label: "auth.spec.ts", node_type: "test", confidence: "medium", confidence_score: 0.82, tier: null, domain: "QA", community: "auth", summary: "인증 회귀 테스트", source: "fallback" },
    { id: "ui-login", label: "Login Form", node_type: "component", confidence: "medium", confidence_score: 0.8, tier: null, domain: "UI", community: "ui", summary: "로그인 화면 컴포넌트", source: "fallback" },
  ],
  edges: [
    { id: "gido-spec", source: "gido", target: "spec-auth", edge_type: "includes", confidence: "high", confidence_score: 0.94, evidence: "platform map" },
    { id: "spec-req", source: "spec-auth", target: "req-login", edge_type: "elaborates", confidence: "high", confidence_score: 0.91, evidence: "requirements" },
    { id: "req-code", source: "req-login", target: "code-auth", edge_type: "implements", confidence: "medium", confidence_score: 0.86, evidence: "trace link" },
    { id: "req-test", source: "req-login", target: "test-auth", edge_type: "validates", confidence: "medium", confidence_score: 0.82, evidence: "test map" },
    { id: "req-ui", source: "req-login", target: "ui-login", edge_type: "describes", confidence: "medium", confidence_score: 0.8, evidence: "screen map" },
  ],
  communities: [
    { id: "auth", label: "Authentication", node_count: 4, cohesion: 0.82, node_ids: ["spec-auth", "req-login", "code-auth", "test-auth"] },
    { id: "ui", label: "User Interface", node_count: 1, cohesion: 0.61, node_ids: ["ui-login"] },
  ],
  health_score: 84,
  stats: {
    total_nodes: 6,
    total_edges: 5,
    total_communities: 2,
    nodes_by_type: { spec: 1, requirement: 1, code: 1, test: 1, component: 1, platform: 1 },
    edges_by_type: { includes: 1, elaborates: 1, implements: 1, validates: 1, describes: 1 },
  },
};

interface ClusterResponse {
  clusters: ClusterItem[];
}

interface ClusterItem {
  id: string;
  name: string;
  node_count: number;
  edge_count: number;
  density: number;
  layout?: {
    x: number;
    y: number;
    radius: number;
    ring: number;
    angle: number;
  };
}

export default function CopulaGraph() {
  const [selectedId, setSelectedId] = useState("gido");
  const [graphMode, setGraphMode] = useState<CopulaGraphMode>("classified");
  const [showFilters, setShowFilters] = useState(false);
  const [typeFilters, setTypeFilters] = useState<string[]>([]);
  const [clusterFilter, setClusterFilter] = useState("all");
  const [searchFilter, setSearchFilter] = useState("");
  const [minConfidence, setMinConfidence] = useState(0);
  const graphQuery = useQuery({ queryKey: ["copula-graph"], queryFn: () => copulaApi.graph(), refetchInterval: 60_000 });
  const clustersQuery = useQuery({ queryKey: ["copula-clusters"], queryFn: () => fetchApi<ClusterResponse>("/copula/clusters") });

  const graph = graphQuery.data ?? FALLBACK_GRAPH;
  const rawClusters = clustersQuery.data?.clusters ?? graph.communities.map((c) => ({ id: c.id, name: c.label, node_count: c.node_count, edge_count: c.node_ids.length * 2, density: c.cohesion }));
  const availableTypes = useMemo(() => sortedNodeTypes(graph.nodes), [graph.nodes]);
  const availableClusters = useMemo(() => sortedClusters(graph.communities), [graph.communities]);
  const filteredGraph = useMemo(
    () => filterGraph(graph, { typeFilters, clusterFilter, searchFilter, minConfidence }),
    [clusterFilter, graph, minConfidence, searchFilter, typeFilters],
  );
  const relationships = useMemo(
    () => Object.entries(filteredGraph.stats.edges_by_type).map(([type, count]) => ({ type, count })),
    [filteredGraph.stats.edges_by_type],
  );
  const clusters = useMemo(
    () => filteredClusters(filteredGraph, rawClusters),
    [filteredGraph, rawClusters],
  );
  const activeFilterCount =
    typeFilters.length + (clusterFilter === "all" ? 0 : 1) + (searchFilter.trim() ? 1 : 0) + (minConfidence > 0 ? 1 : 0);
  const selectedNode = filteredGraph.nodes.find((node) => node.id === selectedId) ?? filteredGraph.nodes[0];

  const classified = useMemo(
    () => buildClassifiedFlow(filteredGraph.nodes, selectedNode?.id),
    [filteredGraph.nodes, selectedNode?.id],
  );

  const flowNodes = classified.nodes;

  const flowEdges = useMemo<Edge[]>(
    () => filteredGraph.edges.map((edge) => ({
      id: edge.id,
      source: edge.source,
      target: edge.target,
      label: edge.edge_type,
      animated: edge.confidence_score > 0.9,
      type: "smoothstep",
      markerEnd: { type: MarkerType.ArrowClosed, color: "var(--brand-primary)" },
      labelStyle: { fill: "var(--text-muted)", fontSize: 10 },
      labelBgStyle: { fill: "var(--bg-surface)", fillOpacity: 0.9 },
      style: {
        stroke: "var(--brand-primary)",
        strokeWidth: edge.confidence_score >= 0.9 ? 2.4 : 1.6,
      },
    })),
    [filteredGraph.edges],
  );

  return (
    <div data-testid="view-root" data-view="copula" className="p-6 space-y-6">
      <header className="flex flex-col gap-3 xl:flex-row xl:items-center xl:justify-between">
        <div>
          <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
            Copula 지식 그래프
          </h1>
          <p className="text-xs mt-1" style={{ color: "var(--text-muted)" }}>
            스펙, 요구사항, 코드, 테스트, 컴포넌트 관계를 탐색합니다.
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {[
            ["그래프 저장", Save],
            ["그래프 공유", Share2],
            ["임베딩 내보내기", Download],
            ["자동 레이아웃", GitBranch],
            ["지식 자산 추가", Plus],
          ].map(([label, Icon]) => (
            <button key={label as string} className="inline-flex items-center gap-1.5 rounded border px-3 py-1.5 text-xs" style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}>
              <Icon className="w-3.5 h-3.5" />
              {label as string}
            </button>
          ))}
        </div>
      </header>

      <section aria-label="Copula Metrics">
        <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6 gap-3">
          <KpiCard label="총 노드" value={String(filteredGraph.stats.total_nodes)} delta={activeFilterCount ? `${graph.stats.total_nodes} 원본` : ""} icon="CircleDot" />
          <KpiCard label="관계" value={String(filteredGraph.stats.total_edges)} delta={activeFilterCount ? `${graph.stats.total_edges} 원본` : ""} icon="GitBranch" />
          <KpiCard label="지식 자산" value={String(Object.values(filteredGraph.stats.nodes_by_type).reduce((a, b) => a + b, 0))} delta="" icon="Database" />
          <KpiCard label="연결 밀도" value={formatPercent((filteredGraph.stats.total_edges / Math.max(filteredGraph.stats.total_nodes, 1)) * 100)} delta="" icon="Activity" />
          <KpiCard label="클러스터 수" value={String(filteredGraph.stats.total_communities || clusters.length)} delta="" icon="Layers" />
          <KpiCard label="최신 지식 업데이트" value="방금 전" delta="" icon="Clock" />
        </div>
      </section>

      <div className="grid grid-cols-1 xl:grid-cols-[1fr_360px] gap-4">
        <section className="rounded-lg border overflow-hidden" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <div className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-3" style={{ borderColor: "var(--border-default)" }}>
            <div className="flex items-center gap-2 text-xs" style={{ color: "var(--text-secondary)" }}>
              <Layers className="w-4 h-4" />
              {graphMode === "classified" ? "분류형 연결 맵" : graphMode === "large-graph" ? "Large Graph 3D" : "Auto Orbit 3D"}
              <span className="rounded px-2 py-0.5" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" }}>
                {GRAPH_MODES.find((mode) => mode.id === graphMode)?.description}
              </span>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <div
                className="inline-flex rounded-md border p-0.5"
                data-testid="copula-layout-switcher"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}
              >
                {GRAPH_MODES.map((mode) => (
                  <button
                    key={mode.id}
                    type="button"
                    aria-pressed={graphMode === mode.id}
                    className="rounded px-2.5 py-1 text-xs transition-colors"
                    data-testid={`copula-layout-${mode.id}`}
                    onClick={() => setGraphMode(mode.id)}
                    style={{
                      backgroundColor: graphMode === mode.id ? "var(--sidebar-bg-active)" : "transparent",
                      color: graphMode === mode.id ? "var(--sidebar-fg-active)" : "var(--text-secondary)",
                    }}
                  >
                    {mode.label}
                  </button>
                ))}
              </div>
              <button
                type="button"
                aria-expanded={showFilters}
                data-testid="copula-filter-toggle"
                className="inline-flex items-center gap-1 rounded border px-2 py-1 text-xs"
                onClick={() => setShowFilters((open) => !open)}
                style={{
                  borderColor: activeFilterCount ? "var(--brand-primary)" : "var(--border-default)",
                  color: activeFilterCount ? "var(--brand-primary)" : "var(--text-primary)",
                }}
              >
                <Filter className="w-3.5 h-3.5" />
                필터
                {activeFilterCount > 0 && <span className="font-mono">{activeFilterCount}</span>}
              </button>
            </div>
          </div>
          {showFilters && (
            <FilterPanel
              availableTypes={availableTypes}
              availableClusters={availableClusters}
              typeFilters={typeFilters}
              clusterFilter={clusterFilter}
              searchFilter={searchFilter}
              minConfidence={minConfidence}
              totalNodes={graph.nodes.length}
              visibleNodes={filteredGraph.nodes.length}
              onToggleType={(type) => {
                setTypeFilters((current) => {
                  if (current.length === 0) return [type];
                  const next = current.includes(type) ? current.filter((item) => item !== type) : [...current, type];
                  return next.sort((a, b) => a.localeCompare(b));
                });
              }}
              onClusterChange={setClusterFilter}
              onSearchChange={setSearchFilter}
              onConfidenceChange={setMinConfidence}
              onReset={() => {
                setTypeFilters([]);
                setClusterFilter("all");
                setSearchFilter("");
                setMinConfidence(0);
              }}
            />
          )}
          {graphMode === "classified" ? (
            <>
              <div
                className="flex flex-wrap gap-2 border-b px-4 py-2"
                data-testid="copula-classification-legend"
                style={{ borderColor: "var(--border-default)" }}
              >
                {classified.groups.map((group) => (
                  <span
                    key={group.type}
                    className="inline-flex items-center gap-1.5 rounded-full border px-2 py-1 text-[11px]"
                    style={{ borderColor: group.color, color: "var(--text-secondary)" }}
                  >
                    <span className="h-2 w-2 rounded-full" style={{ backgroundColor: group.color }} />
                    {group.label}
                    <span className="font-mono" style={{ color: "var(--text-muted)" }}>{group.count}</span>
                  </span>
                ))}
              </div>
              <div data-testid="copula-graph" className="h-[520px]">
                <ReactFlow
                  nodes={flowNodes}
                  edges={flowEdges}
                  onNodeClick={(_, node) => {
                    if (filteredGraph.nodes.some((asset) => asset.id === node.id)) {
                      setSelectedId(node.id);
                    }
                  }}
                  fitView
                >
                  <Background />
                  <Controls />
                  <MiniMap pannable zoomable />
                </ReactFlow>
              </div>
            </>
          ) : (
            <ForceGraph3DPanel
              graph={filteredGraph}
              mode={graphMode}
              selectedId={selectedNode?.id}
              onSelect={setSelectedId}
            />
          )}
        </section>

        <RightInspector selectedNode={selectedNode} relationships={relationships} clusters={clusters} />
      </div>

      <section className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <DonutChart title="클러스터 분포" data={clusters.map((c, i) => ({ name: c.name, value: c.node_count, color: chartColor(i) }))} height={220} />
        <DonutChart title="지식 자산 유형" data={Object.entries(filteredGraph.stats.nodes_by_type).map(([name, value], i) => ({ name, value, color: chartColor(i) }))} height={220} />
        <DonutChart title="관계 유형 분포" data={relationships.map((r, i) => ({ name: r.type, value: r.count, color: chartColor(i) }))} height={220} />
      </section>
    </div>
  );
}

interface GraphFilters {
  typeFilters: string[];
  clusterFilter: string;
  searchFilter: string;
  minConfidence: number;
}

function FilterPanel({
  availableTypes,
  availableClusters,
  typeFilters,
  clusterFilter,
  searchFilter,
  minConfidence,
  totalNodes,
  visibleNodes,
  onToggleType,
  onClusterChange,
  onSearchChange,
  onConfidenceChange,
  onReset,
}: {
  availableTypes: string[];
  availableClusters: { id: string; label: string; node_count: number }[];
  typeFilters: string[];
  clusterFilter: string;
  searchFilter: string;
  minConfidence: number;
  totalNodes: number;
  visibleNodes: number;
  onToggleType: (type: string) => void;
  onClusterChange: (cluster: string) => void;
  onSearchChange: (query: string) => void;
  onConfidenceChange: (confidence: number) => void;
  onReset: () => void;
}) {
  return (
    <div
      className="grid gap-3 border-b px-4 py-3 text-xs md:grid-cols-[1.2fr_1fr] xl:grid-cols-[1.2fr_1fr_1fr_auto]"
      data-testid="copula-filter-panel"
      style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}
    >
      <label className="flex flex-col gap-1">
        <span style={{ color: "var(--text-muted)" }}>검색</span>
        <input
          data-testid="copula-filter-search"
          value={searchFilter}
          onChange={(event) => onSearchChange(event.target.value)}
          placeholder="노드명, ID, 도메인"
          className="rounded border px-2 py-1.5 outline-none"
          style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
        />
      </label>

      <label className="flex flex-col gap-1">
        <span style={{ color: "var(--text-muted)" }}>클러스터</span>
        <select
          data-testid="copula-filter-cluster"
          value={clusterFilter}
          onChange={(event) => onClusterChange(event.target.value)}
          className="rounded border px-2 py-1.5 outline-none"
          style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
        >
          <option value="all">전체 클러스터</option>
          {availableClusters.slice(0, 80).map((cluster) => (
            <option key={cluster.id} value={cluster.id}>
              {cluster.label} ({cluster.node_count})
            </option>
          ))}
        </select>
      </label>

      <label className="flex flex-col gap-1">
        <span style={{ color: "var(--text-muted)" }}>최소 신뢰도 {formatPercent(minConfidence * 100)}</span>
        <input
          data-testid="copula-filter-confidence"
          type="range"
          min={0}
          max={100}
          step={5}
          value={Math.round(minConfidence * 100)}
          onChange={(event) => onConfidenceChange(Number(event.target.value) / 100)}
        />
      </label>

      <div className="flex flex-col justify-end gap-1">
        <div className="font-mono" data-testid="copula-filter-summary" style={{ color: "var(--text-secondary)" }}>
          {visibleNodes} / {totalNodes}
        </div>
        <button
          type="button"
          data-testid="copula-filter-reset"
          className="rounded border px-2 py-1.5"
          onClick={onReset}
          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
        >
          초기화
        </button>
      </div>

      <div className="flex flex-wrap gap-2 md:col-span-2 xl:col-span-4">
        {availableTypes.map((type) => {
          const active = typeFilters.length === 0 || typeFilters.includes(type);
          const meta = metaForType(type);
          return (
            <button
              key={type}
              type="button"
              aria-pressed={active}
              data-testid={`copula-filter-type-${testIdPart(type)}`}
              className="rounded border px-2 py-1"
              onClick={() => onToggleType(type)}
              style={{
                borderColor: active ? meta.color : "var(--border-default)",
                backgroundColor: active ? meta.bg : "transparent",
                color: active ? "var(--text-primary)" : "var(--text-muted)",
              }}
            >
              {meta.label}
            </button>
          );
        })}
      </div>
    </div>
  );
}

function filterGraph(graph: GraphResponse, filters: GraphFilters): GraphResponse {
  const query = filters.searchFilter.trim().toLowerCase();
  const selectedTypes = new Set(filters.typeFilters);
  const clusterMembers =
    filters.clusterFilter === "all"
      ? null
      : new Set(graph.communities.find((community) => community.id === filters.clusterFilter)?.node_ids ?? []);
  const nodes = graph.nodes.filter((node) => {
    if (selectedTypes.size > 0 && !selectedTypes.has(node.node_type)) return false;
    if (clusterMembers && !clusterMembers.has(node.id)) return false;
    if (node.confidence_score < filters.minConfidence) return false;
    if (!query) return true;

    return [node.id, node.label, node.summary, node.domain, node.source, node.node_type]
      .filter(Boolean)
      .some((value) => value.toLowerCase().includes(query));
  });

  const nodeIds = new Set(nodes.map((node) => node.id));
  const edges = graph.edges.filter((edge) => nodeIds.has(edge.source) && nodeIds.has(edge.target));
  const communities = graph.communities
    .map((community) => {
      const visibleNodeIds = community.node_ids.filter((id) => nodeIds.has(id));
      return {
        ...community,
        node_count: visibleNodeIds.length,
        node_ids: visibleNodeIds,
      };
    })
    .filter((community) => community.node_count > 0);

  return {
    ...graph,
    nodes,
    edges,
    communities,
    stats: {
      ...graph.stats,
      total_nodes: nodes.length,
      total_edges: edges.length,
      total_communities: communities.length,
      nodes_by_type: countBy(nodes, (node) => node.node_type),
      edges_by_type: countBy(edges, (edge) => edge.edge_type),
    },
  };
}

function filteredClusters(graph: GraphResponse, clusters: ClusterItem[]) {
  const clusterById = new Map(clusters.map((cluster) => [cluster.id, cluster]));
  return graph.communities.map((community) => {
    const source = clusterById.get(community.id);
    const memberIds = new Set(community.node_ids);
    const edgeCount = graph.edges.filter((edge) => memberIds.has(edge.source) && memberIds.has(edge.target)).length;
    return {
      id: community.id,
      name: source?.name ?? community.label,
      node_count: community.node_count,
      edge_count: edgeCount,
      density: source?.density ?? community.cohesion,
      layout: source?.layout,
    };
  });
}

function sortedNodeTypes(nodes: CopulaNode[]) {
  return Array.from(new Set(nodes.map((node) => node.node_type))).sort((a, b) => {
    const ai = TYPE_ORDER.indexOf(a.toLowerCase());
    const bi = TYPE_ORDER.indexOf(b.toLowerCase());
    if (ai !== -1 || bi !== -1) {
      return (ai === -1 ? Number.MAX_SAFE_INTEGER : ai) - (bi === -1 ? Number.MAX_SAFE_INTEGER : bi);
    }
    return a.localeCompare(b);
  });
}

function sortedClusters(communities: GraphResponse["communities"]) {
  return communities
    .map((community) => ({ id: community.id, label: community.label, node_count: community.node_count }))
    .sort((a, b) => b.node_count - a.node_count || a.label.localeCompare(b.label));
}

function countBy<T>(items: T[], getKey: (item: T) => string) {
  return items.reduce<Record<string, number>>((acc, item) => {
    const key = getKey(item);
    acc[key] = (acc[key] ?? 0) + 1;
    return acc;
  }, {});
}

function metaForType(type: string) {
  return TYPE_META[type.toLowerCase()] ?? { label: titleCase(type), color: "var(--text-muted)", bg: "var(--bg-elevated)" };
}

function testIdPart(value: string) {
  return value.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

function buildClassifiedFlow(nodes: CopulaNode[], selectedId?: string) {
  const grouped = nodes.reduce<Record<string, CopulaNode[]>>((acc, node) => {
    const type = node.node_type || "unknown";
    acc[type] = acc[type] ?? [];
    acc[type].push(node);
    return acc;
  }, {});

  const orderedTypes = Object.keys(grouped).sort((a, b) => {
    const ai = TYPE_ORDER.includes(a.toLowerCase()) ? TYPE_ORDER.indexOf(a.toLowerCase()) : Number.MAX_SAFE_INTEGER;
    const bi = TYPE_ORDER.includes(b.toLowerCase()) ? TYPE_ORDER.indexOf(b.toLowerCase()) : Number.MAX_SAFE_INTEGER;
    if (ai !== bi) return ai - bi;
    return a.localeCompare(b);
  });

  const groups = orderedTypes.map((type, index) => {
    const meta = metaForType(type);
    return {
      type,
      id: `group:${type}`,
      label: meta.label,
      color: meta.color,
      bg: meta.bg,
      count: grouped[type].length,
      x: index * (GROUP_WIDTH + GROUP_GAP),
      height: Math.max(178, GROUP_PADDING_TOP + grouped[type].length * (NODE_HEIGHT + NODE_GAP) + 14),
    };
  });

  const groupNodes: Node[] = groups.map((group) => ({
    id: group.id,
    type: "group",
    data: { label: `${group.label} · ${group.count}` },
    position: { x: group.x, y: 0 },
    selectable: false,
    draggable: false,
    style: {
      width: GROUP_WIDTH,
      height: group.height,
      border: `1px solid ${group.color}`,
      borderRadius: 12,
      background: group.bg,
      color: "var(--text-muted)",
      fontSize: 11,
      fontWeight: 700,
      padding: 10,
      textTransform: "uppercase",
    },
  }));

  const groupLabelNodes: Node[] = groups.map((group) => ({
    id: `group-label:${group.type}`,
    parentNode: group.id,
    extent: "parent" as const,
    data: { label: `${group.label} · ${group.count}` },
    position: { x: 14, y: 12 },
    selectable: false,
    draggable: false,
    style: {
      width: GROUP_WIDTH - 28,
      background: "transparent",
      border: "none",
      color: "var(--text-muted)",
      fontSize: 11,
      fontWeight: 800,
      letterSpacing: 0,
      padding: 0,
      textAlign: "left",
      textTransform: "uppercase",
    },
  }));

  const assetNodes: Node[] = groups.flatMap((group) =>
    grouped[group.type].map((node, index) => ({
      id: node.id,
      parentNode: group.id,
      extent: "parent" as const,
      data: { label: node.label },
      position: {
        x: 16,
        y: GROUP_PADDING_TOP + index * (NODE_HEIGHT + NODE_GAP),
      },
      style: {
        width: GROUP_WIDTH - 32,
        minHeight: NODE_HEIGHT,
        background: NODE_COLORS[node.node_type] ?? "var(--bg-elevated)",
        color: "white",
        border: selectedId === node.id ? "2px solid var(--text-primary)" : "1px solid rgba(255,255,255,0.45)",
        borderRadius: 8,
        boxShadow: selectedId === node.id ? "0 0 0 3px color-mix(in srgb, var(--brand-primary) 26%, transparent)" : "0 8px 18px rgba(0,0,0,0.12)",
        fontSize: 12,
        fontWeight: 600,
        padding: "9px 10px",
      },
    })),
  );

  return { nodes: [...groupNodes, ...groupLabelNodes, ...assetNodes], groups };
}

function ForceGraph3DPanel({
  graph,
  mode,
  selectedId,
  onSelect,
}: {
  graph: GraphResponse;
  mode: Exclude<CopulaGraphMode, "classified">;
  selectedId?: string;
  onSelect: (id: string) => void;
}) {
  const containerRef = useRef<HTMLDivElement>(null);
  const graphRef = useRef<ForceGraphMethods<ForceNode, ForceLink>>();
  const [width, setWidth] = useState(960);
  const forceData = useMemo(() => toForceGraphData(graph), [graph]);
  const isWebGLSupported = typeof window !== "undefined" && typeof WebGLRenderingContext !== "undefined";

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return undefined;
    const syncSize = () => {
      const rect = container.getBoundingClientRect();
      if (rect.width > 0) {
        setWidth(Math.floor(rect.width));
      }
    };
    syncSize();
    const resizeObserver = new ResizeObserver(syncSize);
    resizeObserver.observe(container);
    return () => resizeObserver.disconnect();
  }, []);

  useEffect(() => {
    const instance = graphRef.current;
    if (!instance || !isWebGLSupported) return undefined;

    window.setTimeout(() => instance.zoomToFit(500, 48), 250);
    if (mode !== "auto-orbit") {
      instance.cameraPosition({ z: 620 });
      return undefined;
    }

    const distance = 760;
    let angle = 0;
    instance.cameraPosition({ z: distance });
    const orbitTimer = window.setInterval(() => {
      instance.cameraPosition(
        {
          x: distance * Math.sin(angle),
          z: distance * Math.cos(angle),
        },
        { x: 0, y: 0, z: 0 },
        0,
      );
      angle += Math.PI / 360;
    }, 24);
    return () => {
      window.clearInterval(orbitTimer);
    };
  }, [forceData, isWebGLSupported, mode]);

  useEffect(() => {
    const instance = graphRef.current;
    if (!instance || !selectedId) return;
    instance.refresh();
  }, [selectedId]);

  return (
    <div
      className="relative overflow-hidden"
      data-testid={mode === "large-graph" ? "copula-3d-large-graph" : "copula-3d-orbit-graph"}
      style={{
        height: FORCE_GRAPH_HEIGHT,
        background: "radial-gradient(circle at 50% 35%, rgba(59, 130, 246, 0.18), rgba(2, 6, 23, 0.96) 58%)",
      }}
    >
      <div ref={containerRef} className="h-full w-full">
        {isWebGLSupported && (
          <ForceGraph3D<ForceNode, ForceLink>
            ref={graphRef}
            width={width}
            height={FORCE_GRAPH_HEIGHT}
            graphData={forceData}
            backgroundColor="rgba(2,6,23,0)"
            showNavInfo={false}
            nodeRelSize={4}
            nodeVal={(node) => node.val}
            nodeLabel={(node) => (
              <div>
                <b>{node.label}</b>
                <br />
                {node.type} · {formatPercent(node.confidence * 100)}
                <br />
                {node.summary}
              </div>
            )}
            nodeColor={(node) => (node.id === selectedId ? "#ffffff" : node.color)}
            nodeAutoColorBy="group"
            linkColor={(link) => link.color}
            linkLabel={(link) => link.label}
            linkOpacity={0.38}
            linkWidth={(link) => (link.confidence >= 0.9 ? 1.8 : 1)}
            linkDirectionalArrowLength={mode === "auto-orbit" ? 4 : 0}
            linkDirectionalArrowRelPos={0.8}
            linkDirectionalParticles={mode === "large-graph" ? 1 : 2}
            linkDirectionalParticleSpeed={0.004}
            linkDirectionalParticleWidth={1.4}
            cooldownTicks={mode === "large-graph" ? 80 : 130}
            warmupTicks={mode === "large-graph" ? 20 : 0}
            enableNodeDrag={mode !== "auto-orbit"}
            enableNavigationControls={mode !== "auto-orbit"}
            onNodeClick={(node) => onSelect(node.id)}
          />
        )}
      </div>
      <div className="pointer-events-none absolute left-4 top-4 rounded border px-3 py-2 text-xs backdrop-blur" style={{ borderColor: "rgba(255,255,255,0.18)", color: "white", backgroundColor: "rgba(2,6,23,0.62)" }}>
        <strong>{mode === "large-graph" ? "React large graph" : "Camera auto orbit"}</strong>
        <span className="ml-2" style={{ color: "rgba(255,255,255,0.68)" }}>
          {forceData.nodes.length} nodes / {forceData.links.length} links
        </span>
      </div>
      {!isWebGLSupported && (
        <div className="absolute inset-0 flex items-center justify-center text-xs" style={{ color: "rgba(255,255,255,0.76)" }}>
          3D 렌더러를 사용할 수 없는 환경입니다.
        </div>
      )}
    </div>
  );
}

function toForceGraphData(graph: GraphResponse) {
  const nodes: ForceNode[] = graph.nodes.map((node) => ({
    id: node.id,
    label: node.label,
    type: node.node_type,
    group: node.community ?? node.node_type,
    color: colorForType(node.node_type),
    summary: node.summary,
    confidence: node.confidence_score,
    val: 5 + Math.max(0, Math.round(node.confidence_score * 8)),
  }));

  const links: ForceLink[] = graph.edges.map((edge) => ({
    source: edge.source,
    target: edge.target,
    label: edge.edge_type,
    color: "rgba(96,165,250,0.74)",
    confidence: edge.confidence_score,
  }));

  return { nodes, links };
}

function RightInspector({
  selectedNode,
  relationships,
  clusters,
}: {
  selectedNode?: CopulaNode;
  relationships: { type: string; count: number }[];
  clusters: ClusterItem[];
}) {
  return (
    <aside data-testid="copula-inspector" className="rounded-lg border p-4 space-y-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
      <section>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>노드 상세 정보</h2>
        <dl className="space-y-2 text-xs">
          <Info label="타입" value={selectedNode?.node_type ?? "-"} />
          <Info label="ID" value={selectedNode?.id ?? "-"} />
          <Info label="이름" value={selectedNode?.label ?? "-"} />
          <Info label="상태" value={selectedNode?.confidence ?? "-"} />
          <Info label="작성자" value="Copula" />
          <Info label="태그" value={[selectedNode?.domain, selectedNode?.tier].filter(Boolean).join(", ") || "-"} />
        </dl>
        <p className="text-xs mt-3 leading-5" style={{ color: "var(--text-muted)" }}>{selectedNode?.summary ?? "선택된 노드가 없습니다."}</p>
      </section>

      <section>
        <h3 className="text-sm font-semibold mb-2" style={{ color: "var(--text-primary)" }}>연결 관계</h3>
        <div className="space-y-1">
          {relationships.slice(0, 6).map((item) => (
            <div key={item.type} className="flex justify-between rounded px-2 py-1 text-xs" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)" }}>
              <span>{item.type}</span>
              <span className="font-mono">{item.count}</span>
            </div>
          ))}
        </div>
      </section>

      <section>
        <h3 className="text-sm font-semibold mb-2" style={{ color: "var(--text-primary)" }}>클러스터 정보</h3>
        <ClusterLayoutMap clusters={clusters} />
        <div className="space-y-2">
          {clusters.slice(0, 4).map((cluster) => (
            <div key={cluster.id} className="rounded border p-2 text-xs" style={{ borderColor: "var(--border-default)" }}>
              <div className="flex justify-between" style={{ color: "var(--text-primary)" }}>
                <span>{cluster.name}</span>
                <span>{formatPercent(cluster.density * 100)}</span>
              </div>
              <div className="mt-1" style={{ color: "var(--text-muted)" }}>
                노드 {cluster.node_count} / 엣지 {cluster.edge_count}
              </div>
            </div>
          ))}
        </div>
      </section>
    </aside>
  );
}

function ClusterLayoutMap({ clusters }: { clusters: ClusterItem[] }) {
  const positioned = clusters.filter((cluster) => cluster.layout).slice(0, 18);
  if (positioned.length === 0) {
    return null;
  }

  const xs = positioned.map((cluster) => cluster.layout?.x ?? 0);
  const ys = positioned.map((cluster) => cluster.layout?.y ?? 0);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  const spanX = Math.max(maxX - minX, 1);
  const spanY = Math.max(maxY - minY, 1);

  return (
    <div
      data-testid="copula-cluster-layout-map"
      className="relative mb-3 h-40 overflow-hidden rounded border"
      style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}
    >
      {positioned.map((cluster, index) => {
        const layout = cluster.layout!;
        const left = 12 + ((layout.x - minX) / spanX) * 76;
        const top = 12 + ((layout.y - minY) / spanY) * 76;
        const size = Math.max(16, Math.min(44, layout.radius));
        return (
          <div
            key={cluster.id}
            className="absolute grid place-items-center rounded-full text-[10px] font-semibold"
            title={`${cluster.name}: ${cluster.node_count}`}
            style={{
              left: `${left}%`,
              top: `${top}%`,
              width: size,
              height: size,
              marginLeft: -size / 2,
              marginTop: -size / 2,
              backgroundColor: chartColor(index),
              color: "white",
              boxShadow: "0 8px 18px rgba(0,0,0,0.18)",
            }}
          >
            {cluster.node_count}
          </div>
        );
      })}
    </div>
  );
}

function Info({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-3">
      <dt style={{ color: "var(--text-muted)" }}>{label}</dt>
      <dd className="text-right" style={{ color: "var(--text-secondary)" }}>{value}</dd>
    </div>
  );
}

function titleCase(value: string) {
  return value.replace(/[-_]/g, " ").replace(/\b\w/g, (char) => char.toUpperCase());
}

function colorForType(type: string) {
  return {
    platform: "#22c55e",
    spec: "#3b82f6",
    requirement: "#8b5cf6",
    component: "#06b6d4",
    code: "#10b981",
    test: "#f59e0b",
    document: "#94a3b8",
  }[type.toLowerCase()] ?? "#64748b";
}

function chartColor(index: number) {
  return [
    "var(--brand-primary)",
    "var(--brand-accent)",
    "var(--status-success)",
    "var(--status-warning)",
    "var(--status-danger)",
    "var(--status-info)",
  ][index % 6];
}
