import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Download, Filter, GitBranch, Layers, Plus, Save, Share2, Trash2, Pencil, X, Sparkles } from "lucide-react";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DonutChart } from "@/components/charts/DonutChart";
import { copulaApi, type CopulaNode, type CopulaEdge, type GraphResponse } from "@/api/copula";
import { fetchApi } from "@/api/client";
import { formatPercent } from "@/lib/number-format";
import AddNodeModal from "@/components/copula/AddNodeModal";
import AICopilotPanel from "@/components/copula/AICopilotPanel";
import KnowledgeGraphView from "@/components/copula/KnowledgeGraphView";

const TYPE_META: Record<string, { label: string; color: string; bg: string }> = {
  platform: { label: "Platform", color: "var(--brand-primary)", bg: "color-mix(in srgb, var(--brand-primary) 12%, transparent)" },
  spec: { label: "Spec", color: "var(--brand-primary)", bg: "color-mix(in srgb, var(--brand-primary) 10%, transparent)" },
  requirement: { label: "Requirement", color: "var(--brand-accent)", bg: "color-mix(in srgb, var(--brand-accent) 10%, transparent)" },
  component: { label: "Component", color: "var(--status-info)", bg: "color-mix(in srgb, var(--status-info) 10%, transparent)" },
  code: { label: "Code", color: "var(--status-success)", bg: "color-mix(in srgb, var(--status-success) 10%, transparent)" },
  test: { label: "Test", color: "var(--status-warning)", bg: "color-mix(in srgb, var(--status-warning) 12%, transparent)" },
  document: { label: "Document", color: "var(--text-muted)", bg: "color-mix(in srgb, var(--text-muted) 10%, transparent)" },
  rule: { label: "Rule", color: "var(--status-warning)", bg: "color-mix(in srgb, var(--status-warning) 10%, transparent)" },
  concept: { label: "Concept", color: "var(--brand-accent)", bg: "color-mix(in srgb, var(--brand-accent) 10%, transparent)" },
  integration: { label: "연계정보", color: "#14d9c4", bg: "rgba(20,217,196,0.12)" },
  plugin: { label: "Plugin", color: "#4f8cff", bg: "rgba(79,140,255,0.13)" },
  knowledge: { label: "Knowledge", color: "#14d9c4", bg: "rgba(20,217,196,0.13)" },
};

const TYPE_ORDER = ["platform", "integration", "knowledge", "plugin", "spec", "rule", "requirement", "component", "code", "test", "document", "concept"];
type KnowledgeLayerId = "spec" | "rule" | "gido-system" | "copula";

const KNOWLEDGE_LAYERS: { id: KnowledgeLayerId; label: string; description: string; color: string; bg: string }[] = [
  { id: "spec", label: "Spec", description: "G-* 스펙", color: "var(--brand-primary)", bg: "color-mix(in srgb, var(--brand-primary) 12%, transparent)" },
  { id: "rule", label: "Rule", description: "규칙/헌법", color: "var(--status-warning)", bg: "color-mix(in srgb, var(--status-warning) 12%, transparent)" },
  { id: "gido-system", label: "GIDO 시스템", description: "플랫폼/시스템", color: "#4f8cff", bg: "rgba(79,140,255,0.14)" },
  { id: "copula", label: "Copula", description: "GIDO 시스템 전체 지식", color: "#14d9c4", bg: "rgba(20,217,196,0.14)" },
];
const DEFAULT_LAYER_FILTERS = KNOWLEDGE_LAYERS.map((layer) => layer.id);

type GidoPluginSkillGroupId =
  | "core"
  | "spec"
  | "code"
  | "analyze"
  | "check"
  | "muse"
  | "sponte"
  | "fde"
  | "harness"
  | "project"
  | "hooks"
  | "utility";

const GIDO_PLUGIN_SKILL_PATHS = [
  "analyze/diff",
  "analyze/gap",
  "analyze/impact",
  "analyze/learn",
  "analyze/learn-full",
  "analyze/learn-lite",
  "analyze/mapping",
  "analyze/reverse",
  "analyze/review",
  "analyze/sync",
  "brainstorm",
  "check/compliance",
  "check/gate",
  "check/quality",
  "check/red-flags",
  "check/security",
  "check/spec",
  "code/analyze",
  "code/create",
  "code/fix",
  "code/review",
  "code/ship",
  "code/tdd",
  "code/trailer",
  "fde/brainstorm",
  "fde/export",
  "fde/generate",
  "fde/list",
  "fde/serve",
  "fde/verify",
  "gido",
  "harness",
  "harness/build",
  "harness/coord",
  "harness/plan",
  "harness/review",
  "harness/triage",
  "harness/ux",
  "harness/verify",
  "help",
  "hooks/list",
  "hooks/register",
  "hooks/remove",
  "hooks/run",
  "init",
  "muse/analyze",
  "muse/append",
  "muse/claude",
  "muse/init",
  "muse/inject-context",
  "muse/list",
  "muse/read",
  "muse/suggest",
  "muse/suggestions",
  "muse/write",
  "project/implement",
  "project/init",
  "project/plan",
  "project/progress",
  "project/status",
  "project/workflow",
  "project/worktree",
  "quality/report",
  "spec",
  "spec/edit",
  "spec/export",
  "spec/interview",
  "spec/list",
  "spec/new",
  "spec/parse",
  "spec/status",
  "spec/sync",
  "spec/validate",
  "sponte/query",
  "sponte/report",
  "sponte/resume",
  "sponte/run",
  "sponte/setup",
  "sponte/status",
  "sponte/strategy",
  "svg",
  "tools/list",
  "util/export",
  "util/list",
  "util/search",
] as const;

const GIDO_PLUGIN_SKILL_GROUPS: { id: GidoPluginSkillGroupId; label: string; summary: string; roots: readonly string[] }[] = [
  { id: "core", label: "Core/Help/Init", roots: ["brainstorm", "gido", "help", "init", "svg"], summary: "gido, help, init, brainstorm, svg 플러그인 스킬" },
  { id: "spec", label: "Spec", roots: ["spec"], summary: "spec 생성, 편집, 검증, 동기화, 상태 스킬" },
  { id: "code", label: "Code", roots: ["code"], summary: "code create/tdd/review/fix/analyze/ship/trailer 스킬" },
  { id: "analyze", label: "Analyze", roots: ["analyze"], summary: "diff, gap, impact, mapping, reverse, review, sync, learn 계열 스킬" },
  { id: "check", label: "Check", roots: ["check"], summary: "compliance, gate, quality, security, spec, red-flags 스킬" },
  { id: "muse", label: "MUSE", roots: ["muse"], summary: "MUSE 분석, 제안, 읽기/쓰기, 컨텍스트 주입 플러그인 스킬" },
  { id: "sponte", label: "Sponte", roots: ["sponte"], summary: "Sponte 자율 실험을 실행/조회/보고하는 GIDO 플러그인 하위 스킬" },
  { id: "fde", label: "FDE", roots: ["fde"], summary: "FDE 브레인스토밍, 생성, 검증, 서빙, 내보내기 스킬" },
  { id: "harness", label: "Harness", roots: ["harness"], summary: "plan/build/review/verify/triage/coord/ux 실행 파이프라인 스킬" },
  { id: "project", label: "Project", roots: ["project"], summary: "project init/plan/implement/workflow/progress/status/worktree 스킬" },
  { id: "hooks", label: "Hooks", roots: ["hooks"], summary: "hook list/register/run/remove 스킬" },
  { id: "utility", label: "Utility/Quality/Tools", roots: ["quality", "tools", "util"], summary: "util, tools, quality report 계열 지원 스킬" },
];
const GIDO_PLUGIN_SKILL_COUNT = GIDO_PLUGIN_SKILL_PATHS.length;
const GIDO_PLUGIN_SKILL_SUMMARY = GIDO_PLUGIN_SKILL_GROUPS
  .map((group) => `${group.label} ${gidoPluginSkillCountForGroup(group.id)}개`)
  .join(", ");

const FALLBACK_GRAPH: GraphResponse = {
  nodes: [
    { id: "gido", label: "GIDO Platform", node_type: "platform", confidence: "high", confidence_score: 0.98, tier: "core", domain: "Platform", community: "core", summary: "AI-Native Development Platform 중심 지식 노드", source: "fallback" },
    { id: "spec-auth", label: "AUTH Spec", node_type: "spec", confidence: "high", confidence_score: 0.94, tier: "P0", domain: "Authentication", community: "auth", summary: "로그인/권한 스펙", source: "fallback" },
    { id: "rule-auth", label: "Auth Constitution Rule", node_type: "rule", confidence: "high", confidence_score: 0.89, tier: "policy", domain: "GIDO Rule", community: "rule", summary: "인증 흐름에 적용되는 GIDO 규칙 지식", source: "fallback" },
    { id: "req-login", label: "Login Requirement", node_type: "requirement", confidence: "high", confidence_score: 0.91, tier: "P0", domain: "Authentication", community: "auth", summary: "사용자 로그인 요구사항", source: "fallback" },
    { id: "code-auth", label: "auth.service.ts", node_type: "code", confidence: "medium", confidence_score: 0.86, tier: null, domain: "Backend", community: "auth", summary: "인증 서비스 구현", source: "fallback" },
    { id: "test-auth", label: "auth.spec.ts", node_type: "test", confidence: "medium", confidence_score: 0.82, tier: null, domain: "QA", community: "auth", summary: "인증 회귀 테스트", source: "fallback" },
    { id: "ui-login", label: "Login Form", node_type: "component", confidence: "medium", confidence_score: 0.8, tier: null, domain: "UI", community: "ui", summary: "로그인 화면 컴포넌트", source: "fallback" },
    { id: "sponte-agent", label: "Sponte Agent Loop", node_type: "concept", confidence: "high", confidence_score: 0.9, tier: "engine", domain: "Sponte", community: "sponte", summary: "Sponte 자율 실행 엔진과 작업 루프 지식", source: "fallback" },
    { id: "copula-knowledge", label: "Copula Mesh", node_type: "concept", confidence: "high", confidence_score: 0.9, tier: "knowledge", domain: "Copula", community: "copula", summary: "Copula 지식 추출, 연결, 탐색 모델", source: "fallback" },
  ],
  edges: [
    { id: "gido-spec", source: "gido", target: "spec-auth", edge_type: "includes", confidence: "high", confidence_score: 0.94, evidence: "platform map" },
    { id: "gido-rule", source: "gido", target: "rule-auth", edge_type: "governs", confidence: "high", confidence_score: 0.89, evidence: "rule map" },
    { id: "spec-req", source: "spec-auth", target: "req-login", edge_type: "elaborates", confidence: "high", confidence_score: 0.91, evidence: "requirements" },
    { id: "req-code", source: "req-login", target: "code-auth", edge_type: "implements", confidence: "medium", confidence_score: 0.86, evidence: "trace link" },
    { id: "req-test", source: "req-login", target: "test-auth", edge_type: "validates", confidence: "medium", confidence_score: 0.82, evidence: "test map" },
    { id: "req-ui", source: "req-login", target: "ui-login", edge_type: "describes", confidence: "medium", confidence_score: 0.8, evidence: "screen map" },
    { id: "gido-sponte", source: "gido", target: "sponte-agent", edge_type: "operates", confidence: "high", confidence_score: 0.9, evidence: "engine map" },
    { id: "gido-copula", source: "gido", target: "copula-knowledge", edge_type: "contains", confidence: "high", confidence_score: 0.9, evidence: "knowledge map" },
    { id: "copula-spec", source: "copula-knowledge", target: "spec-auth", edge_type: "maps", confidence: "high", confidence_score: 0.88, evidence: "trace map" },
  ],
  communities: [
    { id: "core", label: "GIDO System", node_count: 1, cohesion: 0.9, node_ids: ["gido"] },
    { id: "auth", label: "Authentication", node_count: 4, cohesion: 0.82, node_ids: ["spec-auth", "req-login", "code-auth", "test-auth"] },
    { id: "ui", label: "User Interface", node_count: 1, cohesion: 0.61, node_ids: ["ui-login"] },
    { id: "rule", label: "Rule Knowledge", node_count: 1, cohesion: 0.72, node_ids: ["rule-auth"] },
    { id: "sponte", label: "Sponte", node_count: 1, cohesion: 0.7, node_ids: ["sponte-agent"] },
    { id: "copula", label: "Copula", node_count: 1, cohesion: 0.74, node_ids: ["copula-knowledge"] },
  ],
  health_score: 84,
  stats: {
    total_nodes: 9,
    total_edges: 9,
    total_communities: 6,
    nodes_by_type: { spec: 1, rule: 1, requirement: 1, code: 1, test: 1, component: 1, platform: 1, concept: 2 },
    edges_by_type: { includes: 1, governs: 1, elaborates: 1, implements: 1, validates: 1, describes: 1, operates: 1, contains: 1, maps: 1 },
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
  const [showFilters, setShowFilters] = useState(false);
  const [typeFilters, setTypeFilters] = useState<string[]>([]);
  const [layerFilters, setLayerFilters] = useState<KnowledgeLayerId[]>(DEFAULT_LAYER_FILTERS);
  const [clusterFilter, setClusterFilter] = useState("all");
  const [searchFilter, setSearchFilter] = useState("");
  const [showAddModal, setShowAddModal] = useState(false);
  const [showCopilot, setShowCopilot] = useState(false);
  const [localNodes, setLocalNodes] = useState<CopulaNode[]>([]);
  const [localEdges, setLocalEdges] = useState<CopulaEdge[]>([]);

  const graphQuery = useQuery({ queryKey: ["copula-graph"], queryFn: () => copulaApi.graph(), refetchInterval: 60_000 });
  const clustersQuery = useQuery({ queryKey: ["copula-clusters"], queryFn: () => fetchApi<ClusterResponse>("/copula/clusters") });

  const apiGraph = graphQuery.data ?? FALLBACK_GRAPH;
  // Merge API data with locally added nodes/edges
  const graph = useMemo(() => withLinkageInfo({
    ...apiGraph,
    nodes: [...apiGraph.nodes, ...localNodes],
    edges: [...apiGraph.edges, ...localEdges],
  }), [apiGraph, localNodes, localEdges]);

  const rawClusters = clustersQuery.data?.clusters ?? graph.communities.map((c) => ({ id: c.id, name: c.label, node_count: c.node_count, edge_count: c.node_ids.length * 2, density: c.cohesion }));
  const availableTypes = useMemo(() => sortedNodeTypes(graph.nodes), [graph.nodes]);
  const availableClusters = useMemo(() => sortedClusters(graph.communities), [graph.communities]);
  const layerCounts = useMemo(() => countKnowledgeLayers(graph.nodes), [graph.nodes]);
  const filteredGraph = useMemo(
    () => filterGraph(graph, { typeFilters, layerFilters, clusterFilter, searchFilter }),
    [clusterFilter, graph, layerFilters, searchFilter, typeFilters],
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
    typeFilters.length + (KNOWLEDGE_LAYERS.length - layerFilters.length) + (clusterFilter === "all" ? 0 : 1) + (searchFilter.trim() ? 1 : 0);
  const selectedNode = filteredGraph.nodes.find((node) => node.id === selectedId) ?? filteredGraph.nodes[0];

  // Handlers for local mutations
  const handleAddNode = (result: { node: CopulaNode; edge?: CopulaEdge }) => {
    setLocalNodes((prev) => [...prev, result.node]);
    if (result.edge) {
      const edge = result.edge;
      setLocalEdges((prev) => [...prev, edge]);
    }
    setSelectedId(result.node.id);
  };

  const handleAIGenerate = (result: { nodes: CopulaNode[]; edges: CopulaEdge[] }) => {
    if (result.nodes[0]) setSelectedId(result.nodes[0].id);
    void graphQuery.refetch();
  };

  const handleDeleteNode = (nodeId: string) => {
    setLocalNodes((prev) => prev.filter((n) => n.id !== nodeId));
    setLocalEdges((prev) => prev.filter((e) => e.source !== nodeId && e.target !== nodeId));
    if (selectedId === nodeId) setSelectedId(filteredGraph.nodes[0]?.id ?? "");
  };

  const handleUpdateNode = (nodeId: string, updates: Partial<CopulaNode>) => {
    // Update in local nodes
    setLocalNodes((prev) => prev.map((n) => n.id === nodeId ? { ...n, ...updates } : n));
    // Also update the filteredGraph source (API data) via local override
    const existingInApi = apiGraph.nodes.find((n) => n.id === nodeId);
    if (existingInApi) {
      setLocalNodes((prev) => {
        const already = prev.find((n) => n.id === nodeId);
        if (already) return prev.map((n) => n.id === nodeId ? { ...n, ...updates } : n);
        return [...prev, { ...existingInApi, ...updates }];
      });
    }
  };

  const handleExport = () => {
    const data = JSON.stringify({ nodes: filteredGraph.nodes, edges: filteredGraph.edges }, null, 2);
    const blob = new Blob([data], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "copula-graph.json";
    a.click();
    URL.revokeObjectURL(url);
  };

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
            ["그래프 저장", Save, () => { /* snapshot API */ }],
            ["그래프 공유", Share2, () => navigator.clipboard?.writeText(window.location.href)],
            ["JSON 내보내기", Download, handleExport],
            ["자동 레이아웃", GitBranch, () => {}],
            ["지식 자산 추가", Plus, () => setShowAddModal(true)],
            ["AI Copilot", Sparkles, () => setShowCopilot(true)],
          ].map(([label, Icon, action]) => {
            const LucideIcon = Icon as React.ComponentType<{ className?: string }>;
            return (
            <button
              key={label as string}
              onClick={action as () => void}
              className="inline-flex items-center gap-1.5 rounded border px-3 py-1.5 text-xs hover:bg-[var(--bg-elevated)] transition-colors"
              style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            >
              <LucideIcon className="w-3.5 h-3.5" />
              {label as string}
            </button>
            );
          })}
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
              지식 그래프
              <span className="rounded px-2 py-0.5" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" }}>
                D3 Force 지식 그래프
              </span>
            </div>
            <div className="flex flex-wrap items-center gap-2">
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
              layerCounts={layerCounts}
              typeFilters={typeFilters}
              layerFilters={layerFilters}
              clusterFilter={clusterFilter}
              searchFilter={searchFilter}
              totalNodes={graph.nodes.length}
              visibleNodes={filteredGraph.nodes.length}
              onToggleType={(type) => {
                setTypeFilters((current) => {
                  if (current.length === 0) return [type];
                  const next = current.includes(type) ? current.filter((item) => item !== type) : [...current, type];
                  return next.sort((a, b) => a.localeCompare(b));
                });
              }}
              onToggleLayer={(layer) => {
                setLayerFilters((current) => {
                  const next = current.includes(layer)
                    ? current.filter((item) => item !== layer)
                    : [...current, layer];
                  return sortKnowledgeLayers(next);
                });
              }}
              onClusterChange={setClusterFilter}
              onSearchChange={setSearchFilter}
              onReset={() => {
                setTypeFilters([]);
                setLayerFilters(DEFAULT_LAYER_FILTERS);
                setClusterFilter("all");
                setSearchFilter("");
              }}
            />
          )}
          <KnowledgeGraphView
            graph={filteredGraph}
            selectedId={selectedNode?.id}
            onSelect={setSelectedId}
          />
        </section>

        <RightInspector
          selectedNode={selectedNode}
          allEdges={filteredGraph.edges}
          relationships={relationships}
          clusters={clusters}
          onUpdate={handleUpdateNode}
          onDelete={handleDeleteNode}
        />
      </div>

      <section className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <DonutChart title="클러스터 분포" data={clusters.map((c, i) => ({ name: c.name, value: c.node_count, color: chartColor(i) }))} height={220} />
        <DonutChart title="지식 자산 유형" data={Object.entries(filteredGraph.stats.nodes_by_type).map(([name, value], i) => ({ name, value, color: chartColor(i) }))} height={220} />
        <DonutChart title="관계 유형 분포" data={relationships.map((r, i) => ({ name: r.type, value: r.count, color: chartColor(i) }))} height={220} />
      </section>

      {showAddModal && (
        <AddNodeModal
          existingNodes={filteredGraph.nodes}
          onAdd={handleAddNode}
          onClose={() => setShowAddModal(false)}
        />
      )}

      {showCopilot && (
        <AICopilotPanel
          nodes={filteredGraph.nodes}
          edges={filteredGraph.edges}
          onGenerate={handleAIGenerate}
        />
      )}
    </div>
  );
}

interface GraphFilters {
  typeFilters: string[];
  layerFilters: KnowledgeLayerId[];
  clusterFilter: string;
  searchFilter: string;
}

function FilterPanel({
  availableTypes,
  availableClusters,
  layerCounts,
  typeFilters,
  layerFilters,
  clusterFilter,
  searchFilter,
  totalNodes,
  visibleNodes,
  onToggleType,
  onToggleLayer,
  onClusterChange,
  onSearchChange,
  onReset,
}: {
  availableTypes: string[];
  availableClusters: { id: string; label: string; node_count: number }[];
  layerCounts: Record<KnowledgeLayerId, number>;
  typeFilters: string[];
  layerFilters: KnowledgeLayerId[];
  clusterFilter: string;
  searchFilter: string;
  totalNodes: number;
  visibleNodes: number;
  onToggleType: (type: string) => void;
  onToggleLayer: (layer: KnowledgeLayerId) => void;
  onClusterChange: (cluster: string) => void;
  onSearchChange: (query: string) => void;
  onReset: () => void;
}) {
  return (
    <div
      className="grid gap-3 border-b px-4 py-3 text-xs md:grid-cols-[1.2fr_1fr_auto]"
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

      <div className="flex flex-wrap gap-2 md:col-span-3">
        <span className="w-full text-[11px] font-semibold" style={{ color: "var(--text-muted)" }}>지식 레이어</span>
        {KNOWLEDGE_LAYERS.map((layer) => {
          const active = layerFilters.includes(layer.id);
          return (
            <button
              key={layer.id}
              type="button"
              aria-pressed={active}
              data-testid={`copula-layer-toggle-${layer.id}`}
              title={layer.description}
              className="rounded border px-2 py-1"
              onClick={() => onToggleLayer(layer.id)}
              style={{
                borderColor: active ? layer.color : "var(--border-default)",
                backgroundColor: active ? layer.bg : "transparent",
                color: active ? "var(--text-primary)" : "var(--text-muted)",
              }}
            >
              {layer.label}
              <span className="ml-1 font-mono text-[10px]" style={{ color: "var(--text-muted)" }}>{layerCounts[layer.id] ?? 0}</span>
            </button>
          );
        })}
      </div>

      <div className="flex flex-wrap gap-2 md:col-span-3">
        <span className="w-full text-[11px] font-semibold" style={{ color: "var(--text-muted)" }}>노드 타입</span>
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
  const selectedLayers = new Set(filters.layerFilters);
  const clusterMembers =
    filters.clusterFilter === "all"
      ? null
      : new Set(graph.communities.find((community) => community.id === filters.clusterFilter)?.node_ids ?? []);
  const nodes = graph.nodes.filter((node) => {
    if (selectedTypes.size > 0 && !selectedTypes.has(canonicalNodeType(node.node_type))) return false;
    if (!knowledgeLayerIds(node).some((layer) => selectedLayers.has(layer))) return false;
    if (clusterMembers && !clusterMembers.has(node.id)) return false;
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
      nodes_by_type: countBy(nodes, (node) => canonicalNodeType(node.node_type)),
      edges_by_type: countBy(edges, (edge) => edge.edge_type),
    },
  };
}

function withLinkageInfo(graph: GraphResponse): GraphResponse {
  const nodes = [...graph.nodes];
  const edges = [...graph.edges];
  const communities = graph.communities.map((community) => ({ ...community, node_ids: [...community.node_ids] }));

  const ensureNode = (node: CopulaNode) => {
    const existing = nodes.find((item) => item.id === node.id || item.label.toLowerCase() === node.label.toLowerCase());
    if (existing) return existing.id;
    nodes.push(node);
    return node.id;
  };

  const findNode = (predicate: (node: CopulaNode) => boolean) =>
    nodes.find((node) => !node.id.endsWith("-linkage-info") && predicate(node))?.id;

  const gidoId = findNode((node) => knowledgeLayerId(node) === "gido-system");
  const specId = findNode((node) => knowledgeLayerId(node) === "spec");
  const ruleId = findNode((node) => knowledgeLayerId(node) === "rule");
  const sponteId = findNode((node) => /sponte|스폰테/.test([node.id, node.label, node.domain, node.community].filter(Boolean).join(" ").toLowerCase()));
  const museId = findNode((node) => /muse|뮤즈/.test([node.id, node.label, node.domain, node.community].filter(Boolean).join(" ").toLowerCase()));
  const copulaId = findNode((node) => knowledgeLayerId(node) === "copula");

  const gidoLinkId = ensureNode({
    id: "gido-linkage-info",
    label: "GIDO 연계정보",
    node_type: "integration",
    confidence: "high",
    confidence_score: 0.92,
    tier: "integration",
    domain: "GIDO System",
    community: "core",
    summary: "GIDO 시스템이 스펙, Rule, Sponte, Copula 지식을 어떻게 연결하는지 설명하는 연계 정보",
    source: "derived",
  });
  const sponteLinkId = ensureNode({
    id: "sponte-linkage-info",
    label: "Sponte 연계정보",
    node_type: "integration",
    confidence: "high",
    confidence_score: 0.9,
    tier: "integration",
    domain: "Sponte",
    community: "sponte",
    summary: "Sponte 자율 실행 엔진과 GIDO/Copula 지식망 사이의 연계 정보",
    source: "derived",
  });
  const copulaLinkId = ensureNode({
    id: "copula-linkage-info",
    label: "Copula 연계정보",
    node_type: "integration",
    confidence: "high",
    confidence_score: 0.9,
    tier: "integration",
    domain: "Copula",
    community: "copula",
    summary: "코풀라 지식 추출, 스펙 추적, Rule 연결 정보를 묶는 연계 정보",
    source: "derived",
  });
  const museSkillId = ensureNode({
    id: "muse-self-improvement-skill",
    label: "MUSE 자가개선 스킬",
    node_type: "plugin",
    confidence: "high",
    confidence_score: 0.9,
    tier: "skill",
    domain: "MUSE",
    community: "muse",
    summary: "MUSE 패턴 관찰, 규칙 생성, 스킬 승격을 수행하는 자가개선 스킬",
    source: "derived",
  });
  const copulaSystemKnowledgeId = ensureNode({
    id: "copula-gido-system-knowledge",
    label: "Copula",
    node_type: "knowledge",
    confidence: "high",
    confidence_score: 0.94,
    tier: "knowledge",
    domain: "Copula",
    community: "copula",
    summary: "Copula가 보유해야 하는 GIDO 시스템 전체 지식: 스펙, Rule, 코드, 문서, MUSE 자가개선 산출물",
    source: "derived",
  });
  const gidoPluginSkillsId = ensureNode({
    id: "gido-plugin-skills",
    label: "GIDO 플러그인 스킬",
    node_type: "plugin",
    confidence: "high",
    confidence_score: 0.95,
    tier: "plugin",
    domain: "GIDO System",
    community: "core",
    summary: `GIDO marketplace/plugins/gido/skills 아래 플러그인 스킬 대표 묶음 (${GIDO_PLUGIN_SKILL_COUNT}개: ${GIDO_PLUGIN_SKILL_SUMMARY})`,
    source: "gido-plugin",
  });
  const pluginGroupIds = GIDO_PLUGIN_SKILL_GROUPS.map((group) =>
    ensureNode({
      id: gidoPluginGroupNodeId(group.id),
      label: `GIDO ${group.label} 플러그인 스킬`,
      node_type: "plugin",
      confidence: "high",
      confidence_score: 0.92,
      tier: "plugin-group",
      domain: "GIDO Plugin",
      community: "core",
      summary: `${group.summary} (${gidoPluginSkillCountForGroup(group.id)}개)`,
      source: "gido-plugin",
    }),
  );
  const pluginSkillIds = GIDO_PLUGIN_SKILL_PATHS.map((path) => {
    const groupId = gidoPluginSkillGroupForPath(path);
    const group = gidoPluginGroupMeta(groupId);
    return ensureNode({
      id: gidoPluginSkillNodeId(path),
      label: `GIDO ${gidoPluginSkillLabel(path)} 스킬`,
      node_type: "plugin",
      confidence: "high",
      confidence_score: 0.86,
      tier: "plugin-skill",
      domain: `GIDO Plugin/${group.label}`,
      community: `gido-plugin-${groupId}`,
      summary: `GIDO marketplace/plugins/gido/skills/${path}/SKILL.md`,
      source: "gido-plugin",
    });
  });

  const ensureEdge = (id: string, source: string | undefined, target: string | undefined, edgeType: string, evidence: string) => {
    if (!source || !target || source === target) return;
    if (edges.some((edge) => edge.id === id || (edge.source === source && edge.target === target && edge.edge_type === edgeType))) return;
    edges.push({ id, source, target, edge_type: edgeType, confidence: "high", confidence_score: 0.9, evidence });
  };

  ensureEdge("link-gido-to-gido-linkage", gidoId, gidoLinkId, "links", "GIDO linkage");
  ensureEdge("link-gido-linkage-to-spec", gidoLinkId, specId, "connects_spec", "GIDO linkage");
  ensureEdge("link-gido-linkage-to-rule", gidoLinkId, ruleId, "connects_rule", "GIDO linkage");
  ensureEdge("link-gido-linkage-to-sponte", gidoLinkId, sponteLinkId, "connects_engine", "GIDO linkage");
  ensureEdge("link-gido-linkage-to-copula", gidoLinkId, copulaLinkId, "connects_knowledge", "GIDO linkage");
  ensureEdge("link-sponte-to-sponte-linkage", sponteId, sponteLinkId, "links", "Sponte linkage");
  ensureEdge("link-sponte-linkage-to-copula", sponteLinkId, copulaId ?? copulaLinkId, "uses_knowledge", "Sponte linkage");
  ensureEdge("link-copula-to-copula-linkage", copulaId, copulaLinkId, "links", "Copula linkage");
  ensureEdge("link-copula-linkage-to-spec", copulaLinkId, specId, "traces_spec", "Copula linkage");
  ensureEdge("link-copula-linkage-to-rule", copulaLinkId, ruleId, "traces_rule", "Copula linkage");
  ensureEdge("link-muse-to-muse-skill", museId, museSkillId, "links_skill", "MUSE skill graph");
  ensureEdge("link-copula-to-system-knowledge", copulaId ?? copulaLinkId, copulaSystemKnowledgeId, "owns_system_knowledge", "Copula owns GIDO system knowledge");
  ensureEdge("system-knowledge-to-gido", copulaSystemKnowledgeId, gidoId ?? gidoLinkId, "contains_system", "Copula knowledge scope");
  ensureEdge("system-knowledge-to-spec", copulaSystemKnowledgeId, specId, "contains_spec", "Copula knowledge scope");
  ensureEdge("system-knowledge-to-rule", copulaSystemKnowledgeId, ruleId, "contains_rule", "Copula knowledge scope");
  ensureEdge("muse-skill-to-system-knowledge", museSkillId, copulaSystemKnowledgeId, "improves_knowledge", "MUSE self-improvement feeds Copula");
  ensureEdge("sponte-experiment-to-system-knowledge", sponteId ?? sponteLinkId, copulaSystemKnowledgeId, "produces_experiment_signal", "Sponte experiment signal only");
  ensureEdge("gido-to-plugin-skills", gidoId ?? gidoLinkId, gidoPluginSkillsId, "owns_plugin_skills", "GIDO plugin skill registry");
  ensureEdge("plugin-skills-to-system-knowledge", gidoPluginSkillsId, copulaSystemKnowledgeId, "feeds_copula_knowledge", "Plugin skills are part of GIDO system knowledge");
  GIDO_PLUGIN_SKILL_GROUPS.forEach((group) => {
    const groupNodeId = gidoPluginGroupNodeId(group.id);
    ensureEdge(`plugin-skills-to-group-${group.id}`, gidoPluginSkillsId, groupNodeId, "contains_plugin_group", "GIDO plugin skill namespace");
    ensureEdge(`plugin-group-${group.id}-to-copula-knowledge`, groupNodeId, copulaSystemKnowledgeId, "indexed_by_copula", "Copula indexes GIDO plugin skill group knowledge");
  });
  GIDO_PLUGIN_SKILL_PATHS.forEach((path) => {
    const groupId = gidoPluginSkillGroupForPath(path);
    ensureEdge(
      `plugin-group-${groupId}-to-skill-${testIdPart(path)}`,
      gidoPluginGroupNodeId(groupId),
      gidoPluginSkillNodeId(path),
      "contains_plugin_skill",
      "GIDO plugin skill file",
    );
  });
  for (const generatedNode of nodes.filter((node) => node.source === "copula-ai" || node.id.startsWith("gido://copula/ai/"))) {
    ensureEdge(`generated-${testIdPart(generatedNode.id)}-to-copula-knowledge`, generatedNode.id, copulaSystemKnowledgeId, "generated_into_copula", "Copula generated knowledge linkage");
  }

  const upsertCommunity = (id: string, label: string, nodeIds: string[]) => {
    const existing = communities.find((community) => community.id === id);
    if (existing) {
      existing.node_ids = Array.from(new Set([...existing.node_ids, ...nodeIds]));
      existing.node_count = existing.node_ids.length;
      return;
    }
    communities.push({ id, label, node_count: nodeIds.length, cohesion: 0.75, node_ids: nodeIds });
  };
  upsertCommunity("core", "GIDO System", [gidoLinkId]);
  upsertCommunity("sponte", "Sponte", [sponteLinkId]);
  upsertCommunity("muse", "MUSE", [museSkillId]);
  upsertCommunity("copula", "Copula", [copulaLinkId]);
  upsertCommunity("copula", "Copula", [copulaSystemKnowledgeId]);
  upsertCommunity("core", "GIDO System", [gidoPluginSkillsId, ...pluginGroupIds, ...pluginSkillIds]);
  GIDO_PLUGIN_SKILL_GROUPS.forEach((group) => {
    const groupSkillIds = GIDO_PLUGIN_SKILL_PATHS
      .filter((path) => gidoPluginSkillGroupForPath(path) === group.id)
      .map((path) => gidoPluginSkillNodeId(path));
    upsertCommunity(`gido-plugin-${group.id}`, `GIDO ${group.label} 플러그인`, [gidoPluginGroupNodeId(group.id), ...groupSkillIds]);
  });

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
      nodes_by_type: countBy(nodes, (node) => canonicalNodeType(node.node_type)),
      edges_by_type: countBy(edges, (edge) => edge.edge_type),
    },
  };
}

function countKnowledgeLayers(nodes: CopulaNode[]) {
  const counts = Object.fromEntries(KNOWLEDGE_LAYERS.map((layer) => [layer.id, 0])) as Record<KnowledgeLayerId, number>;
  for (const node of nodes) {
    for (const layer of knowledgeLayerIds(node)) counts[layer] += 1;
  }
  return counts;
}

function knowledgeLayerIds(node: CopulaNode): KnowledgeLayerId[] {
  return [knowledgeLayerId(node)];
}

function knowledgeLayerId(node: CopulaNode): KnowledgeLayerId {
  const type = canonicalNodeType(node.node_type);
  const domain = (node.domain ?? "").toLowerCase();
  const identityText = [node.id, node.label, node.domain, node.community]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  const text = [node.id, node.label, node.node_type, node.community, node.summary, node.source]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  if (type === "integration") {
    if (/copula|코풀라/.test(identityText)) return "copula";
    if (/gido|platform|system|시스템/.test(identityText)) return "gido-system";
    if (/sponte|스폰테|muse|뮤즈/.test(identityText)) return "gido-system";
  }
  if (type === "plugin") return "gido-system";
  if (type === "knowledge") {
    if (/copula|코풀라/.test(identityText)) return "copula";
    if (/gido|platform|system|시스템/.test(identityText)) return "gido-system";
  }
  if (type === "spec" || /\bg-[a-z]+-/.test(text)) return "spec";
  if (type === "rule" || /rule|constitution|규칙|헌법/.test(text)) return "rule";
  if (type === "platform" || type === "system" || /gido|platform|system|시스템/.test(text) || /gido system|gido 시스템/.test(domain)) return "gido-system";
  if (/copula|코풀라/.test(text) || ((type === "concept" || type === "knowledge") && /copula|코풀라/.test(domain))) return "copula";
  return "gido-system";
}

function sortKnowledgeLayers(layers: KnowledgeLayerId[]) {
  const order = new Map(KNOWLEDGE_LAYERS.map((layer, index) => [layer.id, index]));
  return Array.from(new Set(layers)).sort((a, b) => (order.get(a) ?? 0) - (order.get(b) ?? 0));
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
  return Array.from(new Set(nodes.map((node) => canonicalNodeType(node.node_type)))).sort((a, b) => {
    const ai = TYPE_ORDER.indexOf(a);
    const bi = TYPE_ORDER.indexOf(b);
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
  const canonical = canonicalNodeType(type);
  return TYPE_META[canonical] ?? { label: titleCase(canonical), color: "var(--text-muted)", bg: "var(--bg-elevated)" };
}

function canonicalNodeType(type: string | null | undefined) {
  const normalized = (type || "unknown")
    .trim()
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/[\s-]+/g, "_")
    .toLowerCase();
  if (normalized === "skill" || normalized === "plugin_skill" || normalized === "plugin_skill_group") return "plugin";
  return normalized || "unknown";
}

function gidoPluginSkillGroupForPath(path: string): GidoPluginSkillGroupId {
  const root = path.split("/")[0] ?? path;
  return GIDO_PLUGIN_SKILL_GROUPS.find((group) => group.roots.includes(root))?.id ?? "utility";
}

function gidoPluginGroupMeta(groupId: GidoPluginSkillGroupId) {
  return GIDO_PLUGIN_SKILL_GROUPS.find((group) => group.id === groupId) ?? GIDO_PLUGIN_SKILL_GROUPS[0];
}

function gidoPluginSkillCountForGroup(groupId: GidoPluginSkillGroupId) {
  return GIDO_PLUGIN_SKILL_PATHS.filter((path) => gidoPluginSkillGroupForPath(path) === groupId).length;
}

function gidoPluginGroupNodeId(groupId: GidoPluginSkillGroupId) {
  return `gido-plugin-group-${groupId}`;
}

function gidoPluginSkillNodeId(path: string) {
  return `gido-plugin-skill-${testIdPart(path)}`;
}

function gidoPluginSkillLabel(path: string) {
  return path
    .split("/")
    .map((part) => titleCase(part.replace(/-/g, " ")))
    .join(" / ");
}

function testIdPart(value: string) {
  return value.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

// Enhanced Inspector with edit mode, tags, delete
function RightInspector({
  selectedNode,
  allEdges,
  relationships,
  clusters,
  onUpdate,
  onDelete,
}: {
  selectedNode?: CopulaNode;
  allEdges: CopulaEdge[];
  relationships: { type: string; count: number }[];
  clusters: ClusterItem[];
  onUpdate: (id: string, updates: Partial<CopulaNode>) => void;
  onDelete: (id: string) => void;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const [editName, setEditName] = useState("");
  const [editSummary, setEditSummary] = useState("");
  const [editTags, setEditTags] = useState("");
  const [newTag, setNewTag] = useState("");

  // Per-node relationship breakdown
  const nodeEdges = useMemo(() => {
    if (!selectedNode) return { incoming: [] as CopulaEdge[], outgoing: [] as CopulaEdge[] };
    return {
      incoming: allEdges.filter((e) => e.target === selectedNode.id),
      outgoing: allEdges.filter((e) => e.source === selectedNode.id),
    };
  }, [allEdges, selectedNode]);

  const connectedCount = nodeEdges.incoming.length + nodeEdges.outgoing.length;

  // Relationship type breakdown for this node
  const nodeRelBreakdown = useMemo(() => {
    const all = [...nodeEdges.incoming, ...nodeEdges.outgoing];
    const counts: Record<string, number> = {};
    for (const e of all) counts[e.edge_type] = (counts[e.edge_type] ?? 0) + 1;
    return Object.entries(counts);
  }, [nodeEdges]);

  const startEdit = () => {
    if (!selectedNode) return;
    setEditName(selectedNode.label);
    setEditSummary(selectedNode.summary);
    setEditTags([selectedNode.domain, selectedNode.tier].filter(Boolean).join(", "));
    setIsEditing(true);
  };

  const saveEdit = () => {
    if (!selectedNode) return;
    onUpdate(selectedNode.id, {
      label: editName,
      summary: editSummary,
      domain: editTags.split(",").map((t) => t.trim()).filter(Boolean)[0] ?? selectedNode.domain,
    });
    setIsEditing(false);
  };

  const handleDelete = () => {
    if (!selectedNode) return;
    if (confirm(`"${selectedNode.label}" 노드를 삭제하시겠습니까?`)) {
      onDelete(selectedNode.id);
    }
  };

  return (
    <aside data-testid="copula-inspector" className="rounded-lg border p-4 space-y-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>노드 상세 정보</h2>
        <div className="flex items-center gap-1">
          {!isEditing ? (
            <button onClick={startEdit} className="p-1 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--text-muted)" }} title="편집">
              <Pencil className="w-3.5 h-3.5" />
            </button>
          ) : (
            <>
              <button onClick={saveEdit} className="p-1 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--status-success)" }} title="저장">
                <Save className="w-3.5 h-3.5" />
              </button>
              <button onClick={() => setIsEditing(false)} className="p-1 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--text-muted)" }} title="취소">
                <X className="w-3.5 h-3.5" />
              </button>
            </>
          )}
          <button onClick={handleDelete} className="p-1 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--status-danger)" }} title="삭제">
            <Trash2 className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {isEditing ? (
        <div className="space-y-2">
          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>이름</span>
            <input
              value={editName}
              onChange={(e) => setEditName(e.target.value)}
              className="rounded border px-2 py-1 text-xs outline-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>
          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>설명</span>
            <textarea
              value={editSummary}
              onChange={(e) => setEditSummary(e.target.value)}
              rows={3}
              className="rounded border px-2 py-1 text-xs outline-none resize-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>
          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>태그 (콤마 구분)</span>
            <input
              value={editTags}
              onChange={(e) => setEditTags(e.target.value)}
              className="rounded border px-2 py-1 text-xs outline-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>
        </div>
      ) : (
        <>
          <dl className="space-y-2 text-xs">
            <Info label="타입" value={selectedNode?.node_type ?? "-"} />
            <Info label="ID" value={selectedNode?.id ?? "-"} />
            <Info label="이름" value={selectedNode?.label ?? "-"} />
            <Info label="상태" value={selectedNode?.confidence ?? "-"} />
            <Info label="작성자" value={selectedNode?.source ?? "Copula"} />
            <Info label="연결 수" value={`${connectedCount}`} />
          </dl>

          {/* Tags */}
          <div className="space-y-1">
            <span className="text-xs" style={{ color: "var(--text-muted)" }}>태그</span>
            <div className="flex flex-wrap gap-1">
              {[selectedNode?.domain, selectedNode?.tier].filter(Boolean).map((tag) => (
                <span
                  key={tag}
                  className="inline-flex items-center rounded-full px-2 py-0.5 text-[10px]"
                  style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)", border: "1px solid var(--border-default)" }}
                >
                  #{tag}
                </span>
              ))}
              {newTag.trim() && (
                <span
                  className="inline-flex items-center gap-0.5 rounded-full px-2 py-0.5 text-[10px]"
                  style={{ backgroundColor: "color-mix(in srgb, var(--brand-primary) 15%, transparent)", color: "var(--brand-primary)" }}
                >
                  #{newTag.trim()}
                  <button onClick={() => { onUpdate(selectedNode!.id, { domain: `${selectedNode!.domain},${newTag.trim()}` }); setNewTag(""); }}>
                    <X className="w-2.5 h-2.5" />
                  </button>
                </span>
              )}
            </div>
            <div className="flex gap-1">
              <input
                value={newTag}
                onChange={(e) => setNewTag(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && newTag.trim()) {
                    onUpdate(selectedNode!.id, { domain: `${selectedNode!.domain},${newTag.trim()}` });
                    setNewTag("");
                  }
                }}
                placeholder="태그 추가"
                className="rounded border px-1.5 py-0.5 text-[10px] outline-none flex-1"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
              />
            </div>
          </div>

          <p className="text-xs leading-5" style={{ color: "var(--text-muted)" }}>{selectedNode?.summary ?? "선택된 노드가 없습니다."}</p>
        </>
      )}

      {/* Per-node relationship breakdown */}
      <section>
        <h3 className="text-sm font-semibold mb-2" style={{ color: "var(--text-primary)" }}>연결 관계 ({connectedCount})</h3>
        <div className="space-y-1">
          {nodeRelBreakdown.length > 0 ? nodeRelBreakdown.map(([type, count]) => (
            <div key={type} className="flex justify-between rounded px-2 py-1 text-xs" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)" }}>
              <span>{type}</span>
              <span className="font-mono">{count}</span>
            </div>
          )) : (
            <span className="text-xs" style={{ color: "var(--text-muted)" }}>연결된 관계가 없습니다.</span>
          )}
        </div>
      </section>

      {/* Global relationships */}
      <section>
        <h3 className="text-sm font-semibold mb-2" style={{ color: "var(--text-primary)" }}>전체 관계 유형</h3>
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
  if (positioned.length === 0) return null;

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
