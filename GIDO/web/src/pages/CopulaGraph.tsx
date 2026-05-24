import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import ReactFlow, { Background, Controls, MiniMap, type Edge, type Node } from "reactflow";
import "reactflow/dist/style.css";
import { Download, Filter, GitBranch, Layers, Plus, Save, Share2 } from "lucide-react";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DonutChart } from "@/components/charts/DonutChart";
import { copulaApi, type CopulaNode, type GraphResponse } from "@/api/copula";
import { fetchApi } from "@/api/client";

const NODE_COLORS: Record<string, string> = {
  spec: "var(--brand-primary)",
  requirement: "var(--brand-accent)",
  code: "var(--status-success)",
  test: "var(--status-warning)",
  component: "var(--status-info)",
  document: "var(--text-muted)",
};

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
  clusters: { id: string; name: string; node_count: number; edge_count: number; density: number }[];
}

interface RelationshipResponse {
  relationships: { type: string; count: number }[];
}

export default function CopulaGraph() {
  const [selectedId, setSelectedId] = useState("gido");
  const graphQuery = useQuery({ queryKey: ["copula-graph"], queryFn: () => copulaApi.graph(), refetchInterval: 60_000 });
  const clustersQuery = useQuery({ queryKey: ["copula-clusters"], queryFn: () => fetchApi<ClusterResponse>("/copula/clusters") });
  const relationshipsQuery = useQuery({ queryKey: ["copula-relationships"], queryFn: () => fetchApi<RelationshipResponse>("/copula/relationships") });

  const graph = graphQuery.data ?? FALLBACK_GRAPH;
  const selectedNode = graph.nodes.find((node) => node.id === selectedId) ?? graph.nodes[0];
  const relationships = relationshipsQuery.data?.relationships ?? Object.entries(graph.stats.edges_by_type).map(([type, count]) => ({ type, count }));
  const clusters = clustersQuery.data?.clusters ?? graph.communities.map((c) => ({ id: c.id, name: c.label, node_count: c.node_count, edge_count: c.node_ids.length * 2, density: c.cohesion }));

  const flowNodes = useMemo<Node[]>(
    () => graph.nodes.map((node, index) => ({
      id: node.id,
      data: { label: node.label },
      position: node.id === "gido" ? { x: 360, y: 180 } : radialPosition(index, graph.nodes.length),
      style: {
        background: NODE_COLORS[node.node_type] ?? "var(--bg-elevated)",
        color: "white",
        border: selectedNode?.id === node.id ? "2px solid var(--text-primary)" : "1px solid var(--border-default)",
        borderRadius: 8,
        fontSize: 12,
        padding: 8,
      },
    })),
    [graph.nodes, selectedNode?.id],
  );

  const flowEdges = useMemo<Edge[]>(
    () => graph.edges.map((edge) => ({
      id: edge.id,
      source: edge.source,
      target: edge.target,
      label: edge.edge_type,
      animated: edge.confidence_score > 0.9,
      style: { stroke: "var(--brand-primary)" },
    })),
    [graph.edges],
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
          <KpiCard label="총 노드" value={String(graph.stats.total_nodes)} delta="" icon="CircleDot" />
          <KpiCard label="관계" value={String(graph.stats.total_edges)} delta="" icon="GitBranch" />
          <KpiCard label="지식 자산" value={String(Object.values(graph.stats.nodes_by_type).reduce((a, b) => a + b, 0))} delta="" icon="Database" />
          <KpiCard label="연결 밀도" value={`${Math.round((graph.stats.total_edges / Math.max(graph.stats.total_nodes, 1)) * 100)}%`} delta="" icon="Activity" />
          <KpiCard label="클러스터 수" value={String(graph.stats.total_communities || clusters.length)} delta="" icon="Layers" />
          <KpiCard label="최신 지식 업데이트" value="방금 전" delta="" icon="Clock" />
        </div>
      </section>

      <div className="grid grid-cols-1 xl:grid-cols-[1fr_360px] gap-4">
        <section className="rounded-lg border overflow-hidden" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <div className="flex flex-wrap items-center justify-between gap-3 border-b px-4 py-3" style={{ borderColor: "var(--border-default)" }}>
            <div className="flex items-center gap-2 text-xs" style={{ color: "var(--text-secondary)" }}>
              <Layers className="w-4 h-4" />
              Force Directed
              <span className="rounded px-2 py-0.5" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" }}>클러스터 표시</span>
              <span className="rounded px-2 py-0.5" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" }}>노드/엣지 레이블</span>
            </div>
            <button className="inline-flex items-center gap-1 rounded border px-2 py-1 text-xs" style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}>
              <Filter className="w-3.5 h-3.5" />
              필터
            </button>
          </div>
          <div data-testid="copula-graph" className="h-[520px]">
            <ReactFlow nodes={flowNodes} edges={flowEdges} onNodeClick={(_, node) => setSelectedId(node.id)} fitView>
              <Background />
              <Controls />
              <MiniMap pannable zoomable />
            </ReactFlow>
          </div>
        </section>

        <RightInspector selectedNode={selectedNode} relationships={relationships} clusters={clusters} />
      </div>

      <section className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <DonutChart title="클러스터 분포" data={clusters.map((c, i) => ({ name: c.name, value: c.node_count, color: chartColor(i) }))} height={220} />
        <DonutChart title="지식 자산 유형" data={Object.entries(graph.stats.nodes_by_type).map(([name, value], i) => ({ name, value, color: chartColor(i) }))} height={220} />
        <DonutChart title="관계 유형 분포" data={relationships.map((r, i) => ({ name: r.type, value: r.count, color: chartColor(i) }))} height={220} />
      </section>
    </div>
  );
}

function RightInspector({
  selectedNode,
  relationships,
  clusters,
}: {
  selectedNode?: CopulaNode;
  relationships: { type: string; count: number }[];
  clusters: { id: string; name: string; node_count: number; edge_count: number; density: number }[];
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
        <div className="space-y-2">
          {clusters.slice(0, 4).map((cluster) => (
            <div key={cluster.id} className="rounded border p-2 text-xs" style={{ borderColor: "var(--border-default)" }}>
              <div className="flex justify-between" style={{ color: "var(--text-primary)" }}>
                <span>{cluster.name}</span>
                <span>{Math.round(cluster.density * 100)}%</span>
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

function Info({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-3">
      <dt style={{ color: "var(--text-muted)" }}>{label}</dt>
      <dd className="text-right" style={{ color: "var(--text-secondary)" }}>{value}</dd>
    </div>
  );
}

function radialPosition(index: number, total: number) {
  const angle = ((index / Math.max(total, 1)) * Math.PI * 2) - Math.PI / 2;
  const radius = 220;
  return { x: 360 + Math.cos(angle) * radius, y: 180 + Math.sin(angle) * radius };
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
