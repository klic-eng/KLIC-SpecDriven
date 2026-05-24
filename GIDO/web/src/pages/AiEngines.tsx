import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useParams, Link } from "react-router-dom";
import { Card } from "@/components/ui/card";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CircularProgress } from "@/components/charts/CircularProgress";
import {
  Zap,
  Brain,
  Link2,
  Palette,
} from "lucide-react";
import ReactFlow from "reactflow";
import type { Node, Edge } from "reactflow";
import { Background, Controls } from "reactflow";
import "reactflow/dist/style.css";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useEngineMetrics } from "@/hooks/useEngineMetrics";
import { useEngineConfig } from "@/hooks/useEngineConfig";
import { useEngineLogs } from "@/hooks/useEngineLogs";
import { useSystemResources } from "@/hooks/useSystemResources";
import { useAutonomousMode } from "@/hooks/useAutonomousMode";
import { copulaApi, type GraphResponse } from "@/api/copula";

const FALLBACK_GRAPH: GraphResponse = { nodes: [], edges: [], communities: [], health_score: 0, stats: { total_nodes: 0, total_edges: 0, total_communities: 0, nodes_by_type: {}, edges_by_type: {} } };

function useKnowledgeGraph() {
  const query = useQuery({
    queryKey: ["copula-graph"],
    queryFn: () => copulaApi.graph(),
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK_GRAPH, isFallback: !query.data };
}

const ENGINES = [
  { id: "sponte", label: "Sponte", icon: Zap, description: "자율 실험 루프 엔진" },
  { id: "muse", label: "MUSE", icon: Brain, description: "자기 개선 패턴 엔진" },
  { id: "copula", label: "Copula", icon: Link2, description: "멀티 에이전트 협업 프레임워크" },
  { id: "fde", label: "FDE", icon: Palette, description: "프론트엔드 디자인 엔진" },
] as const;

type EngineStatus = "활성" | "대기" | "제한" | "오프라인";

const FALLBACK_STATUSES: Record<string, EngineStatus> = {
  sponte: "대기",
  muse: "활성",
  copula: "대기",
  fde: "대기",
};

function mapApiStatus(status: string): EngineStatus {
  switch (status) {
    case "running": return "활성";
    case "idle": return "대기";
    case "limit": return "제한";
    default: return "오프라인";
  }
}

function statusColor(status: EngineStatus): string {
  switch (status) {
    case "활성": return "var(--status-success)";
    case "대기": return "var(--text-muted)";
    case "제한": return "var(--status-warning)";
    case "오프라인": return "var(--status-danger)";
  }
}

const FALLBACK_KG_NODES: Node[] = [
  { id: "orchestrator", data: { label: "Orchestrator" }, position: { x: 250, y: 0 } },
  { id: "sponte", data: { label: "Sponte" }, position: { x: 0, y: 120 } },
  { id: "muse", data: { label: "MUSE" }, position: { x: 170, y: 120 } },
  { id: "copula", data: { label: "Copula" }, position: { x: 340, y: 120 } },
  { id: "fde", data: { label: "FDE" }, position: { x: 510, y: 120 } },
  { id: "llm", data: { label: "LLM" }, position: { x: 100, y: 260 } },
  { id: "repo", data: { label: "Repo" }, position: { x: 300, y: 260 } },
  { id: "spec", data: { label: "Specs" }, position: { x: 480, y: 260 } },
];

const FALLBACK_KG_EDGES: Edge[] = [
  { id: "o-sp", source: "orchestrator", target: "sponte" },
  { id: "o-mu", source: "orchestrator", target: "muse" },
  { id: "o-co", source: "orchestrator", target: "copula" },
  { id: "o-fd", source: "orchestrator", target: "fde" },
  { id: "sp-llm", source: "sponte", target: "llm" },
  { id: "mu-llm", source: "muse", target: "llm" },
  { id: "mu-repo", source: "muse", target: "repo" },
  { id: "co-repo", source: "copula", target: "repo" },
  { id: "fd-spec", source: "fde", target: "spec" },
  { id: "sp-spec", source: "sponte", target: "spec" },
];

function graphResponseToFlowNodes(graph: GraphResponse): Node[] {
  const cols = 5;
  return graph.nodes.map((n, i) => ({
    id: n.id,
    data: { label: n.label },
    position: { x: (i % cols) * 170, y: Math.floor(i / cols) * 140 },
  }));
}

function graphResponseToFlowEdges(graph: GraphResponse): Edge[] {
  return graph.edges.map((e) => ({
    id: e.id,
    source: e.source,
    target: e.target,
  }));
}

const LOG_COLORS: Record<string, string> = {
  info: "var(--status-success)",
  warn: "var(--status-warning)",
  error: "var(--status-danger)",
};

export default function AiEngines() {
  const { engine } = useParams<{ engine?: string }>();

  if (engine) {
    return (
      <div data-testid="view-root" data-view="engines" className="p-6 space-y-6">
        <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
          AI 엔진
        </h1>
        <EngineDetailPanel engineId={engine} />
      </div>
    );
  }

  return (
    <div data-testid="view-root" data-view="engines" className="p-6 space-y-6">
      <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
        AI 엔진
      </h1>

      <EngineCards />
      <AgentMetrics />
      <KnowledgeGraphSection />
      <ConfigAndLog />
    </div>
  );
}

function EngineCards() {
  const { data: statusData, isFallback } = useEnginesStatus();

  const statusMap = isFallback
    ? FALLBACK_STATUSES
    : Object.fromEntries(
        statusData.engines.map((e) => [e.name.toLowerCase(), mapApiStatus(e.status)])
      );

  return (
    <section aria-label="Engines">
      <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
        {ENGINES.map((eng) => {
          const status = statusMap[eng.id] ?? "오프라인";
          const Icon = eng.icon;
          return (
            <Link key={eng.id} to={`/engines/${eng.id}`} className="no-underline">
              <Card
                data-testid={`engine-card-${eng.id}`}
                className="p-4 space-y-2 hover:border-[var(--brand-primary)] transition-colors cursor-pointer"
                style={{ backgroundColor: "var(--card-bg)", borderColor: "var(--card-border)" }}
              >
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-1.5">
                    <Icon className="w-4 h-4" style={{ color: "var(--brand-primary)" }} />
                    <span className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
                      {eng.label}
                    </span>
                  </div>
                  <span
                    data-testid={`engine-status-${eng.id}`}
                    className="text-xs font-medium px-1.5 py-0.5 rounded-full"
                    style={{
                      color: statusColor(status),
                      backgroundColor: `color-mix(in srgb, ${statusColor(status)} 15%, transparent)`,
                    }}
                  >
                    {status}
                  </span>
                </div>
                <p className="text-xs" style={{ color: "var(--text-muted)" }}>
                  {eng.description}
                </p>
              </Card>
            </Link>
          );
        })}
      </div>
    </section>
  );
}

function AgentMetrics() {
  const { data: metrics } = useEngineMetrics();

  const formatTokens = (n: number) => n >= 1_000_000 ? `${(n / 1_000_000).toFixed(1)}M` : n.toLocaleString();

  const kpis = [
    { label: "토큰", value: formatTokens(metrics.tokens), delta: "", icon: "Hash" },
    { label: "태스크", value: String(metrics.tasks), delta: "", icon: "ListTodo" },
    { label: "추론", value: String(metrics.inferences), delta: "", icon: "Cpu" },
    { label: "지연 시간", value: `${metrics.latency_ms}ms`, delta: "", icon: "Timer" },
  ];

  return (
    <section aria-label="Agent Metrics">
      <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
        {kpis.map((m) => (
          <KpiCard key={m.label} label={m.label} value={m.value} delta={m.delta} icon={m.icon} />
        ))}
      </div>
    </section>
  );
}

function KnowledgeGraphSection() {
  const { data: sysData, isFallback: sysIsFallback } = useSystemResources();
  const { data: graphData, isFallback: graphIsFallback } = useKnowledgeGraph();

  const nodes = graphIsFallback ? FALLBACK_KG_NODES : graphResponseToFlowNodes(graphData);
  const edges = graphIsFallback ? FALLBACK_KG_EDGES : graphResponseToFlowEdges(graphData);

  return (
    <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
      <section aria-label="Knowledge Graph" className="md:col-span-2">
        <div
          data-testid="knowledge-graph"
          className="rounded-lg border"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <h3 className="text-sm font-semibold p-3 pb-0" style={{ color: "var(--text-primary)" }}>
            지식 그래프
          </h3>
          <div style={{ height: 300 }}>
            <ReactFlow nodes={nodes} edges={edges} fitView>
              <Background />
              <Controls />
            </ReactFlow>
          </div>
        </div>
      </section>

      <section aria-label="Resource Usage" className="flex flex-col gap-4">
        <CircularProgress
          value={sysIsFallback ? 0 : sysData.memory_percent}
          label="메모리"
          subtitle={sysIsFallback ? "--" : `${sysData.memory_used_mb} / ${sysData.memory_total_mb} MB`}
        />
        <CircularProgress
          value={sysIsFallback ? 0 : sysData.cpu_percent}
          label="CPU"
          subtitle={sysIsFallback ? "--" : `${sysData.cpu_percent}%`}
        />
        <CircularProgress
          value={sysIsFallback ? 0 : Math.min(100, (sysData.network_mbps / 1000) * 100)}
          label="네트워크"
          subtitle={sysIsFallback ? "--" : `${sysData.network_mbps} Mbps`}
        />
      </section>
    </div>
  );
}

function ConfigAndLog() {
  return (
    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div className="space-y-4">
        <EngineConfigForm />
        <AutonomousModeToggle />
      </div>
      <ExecutionLog />
    </div>
  );
}

function EngineConfigForm() {
  const { data: config } = useEngineConfig();

  return (
    <div
      data-testid="engine-config-form"
      className="rounded-lg border p-4 space-y-3"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
        엔진 설정
      </h3>
      <div className="space-y-2">
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          모델
          <select
            aria-label="Model"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={config.model}
          >
            <option value="claude-opus-4-7">Claude Opus 4.7</option>
            <option value="claude-sonnet-4-6">Claude Sonnet 4.6</option>
            <option value="claude-haiku-4-5">Claude Haiku 4.5</option>
          </select>
        </label>
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          온도
          <input
            type="number"
            aria-label="Temperature"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={config.temperature}
            min={0}
            max={2}
            step={0.1}
          />
        </label>
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          최대 토큰
          <input
            type="number"
            aria-label="Max tokens"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={config.max_tokens}
            min={256}
            max={128000}
            step={256}
          />
        </label>
      </div>
    </div>
  );
}

function AutonomousModeToggle() {
  const { data: enabled } = useAutonomousMode();
  const [local, setLocal] = useState(false);
  const isActive = enabled ?? local;

  return (
    <div
      data-testid="autonomous-mode-toggle"
      className="rounded-lg border p-4 flex items-center justify-between"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div>
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          자율 모드
        </h3>
        <p className="text-xs" style={{ color: "var(--text-muted)" }}>
          자율 실험 사이클 활성화
        </p>
      </div>
      <button
        role="switch"
        aria-checked={isActive}
        onClick={() => setLocal(!isActive)}
        className="relative w-10 h-5 rounded-full transition-colors"
        style={{ backgroundColor: isActive ? "var(--status-success)" : "var(--bg-inset)" }}
      >
        <span
          className="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-transform"
          style={{ left: isActive ? "22px" : "2px" }}
        />
      </button>
    </div>
  );
}

function ExecutionLog() {
  const { data: logsData } = useEngineLogs();

  return (
    <div
      data-testid="execution-log"
      className="rounded-lg border p-4 space-y-2"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
        실행 로그
      </h3>
      <div className="space-y-1 max-h-64 overflow-y-auto">
        {logsData.entries.map((entry, i) => (
          <div
            key={`${entry.timestamp}-${i}`}
            data-testid="log-entry"
            className="flex items-start gap-2 text-xs py-1"
          >
            <span className="flex-shrink-0 font-mono" style={{ color: "var(--text-muted)" }}>
              {entry.timestamp}
            </span>
            <span
              className="flex-shrink-0 font-medium uppercase w-12"
              style={{ color: LOG_COLORS[entry.level] }}
            >
              {entry.level}
            </span>
            <span style={{ color: "var(--text-secondary)" }}>
              {entry.message}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}

function EngineDetailPanel({ engineId }: { engineId: string }) {
  const { data: statusData } = useEnginesStatus();
  const eng = ENGINES.find((e) => e.id === engineId);
  const apiEntry = statusData.engines.find((e) => e.name.toLowerCase() === engineId);
  const status = apiEntry ? mapApiStatus(apiEntry.status) : "오프라인";
  const Icon = eng?.icon;

  return (
    <section
      data-testid="engine-detail-panel"
      data-engine={engineId}
      className="rounded-lg border p-6 space-y-4"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="flex items-center gap-3">
        {Icon && <Icon className="w-6 h-6" style={{ color: "var(--brand-primary)" }} />}
        <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
          {eng?.label ?? engineId}
        </h2>
        <span
          className="text-xs font-medium px-2 py-0.5 rounded-full"
          style={{
            color: statusColor(status),
            backgroundColor: `color-mix(in srgb, ${statusColor(status)} 15%, transparent)`,
          }}
        >
          {status}
        </span>
      </div>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        {eng?.description ?? "알 수 없는 엔진"} — detail panel content area.
      </p>
    </section>
  );
}
