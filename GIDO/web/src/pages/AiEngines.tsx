import { useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useParams, Link } from "react-router-dom";
import { Card } from "@/components/ui/card";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CircularProgress } from "@/components/charts/CircularProgress";
import {
  Activity,
  ArrowLeft,
  Zap,
  Brain,
  CheckCircle2,
  Database,
  Eye,
  FileText,
  GitBranch,
  Link2,
  LayoutGrid,
  Layers,
  Monitor,
  Palette,
  SlidersHorizontal,
} from "lucide-react";
import ReactFlow from "reactflow";
import type { Node, Edge } from "reactflow";
import { Background, Controls } from "reactflow";
import "reactflow/dist/style.css";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useEngineMetrics } from "@/hooks/useEngineMetrics";
import { useEngineConfig } from "@/hooks/useEngineConfig";
import { useEngineLogs } from "@/hooks/useEngineLogs";
import { useEngineDashboard } from "@/hooks/useEngineDashboard";
import { useSystemResources } from "@/hooks/useSystemResources";
import { useAutonomousMode } from "@/hooks/useAutonomousMode";
import { useFdePrototypes } from "@/hooks/useFde";
import { copulaApi, type GraphResponse } from "@/api/copula";
import type { FdePrototype } from "@/api/fde";
import type { EngineAutonomousLoop, EngineDashboardResponse, EngineLoopNode } from "@/api/engines";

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

function toneColor(tone: string): string {
  switch (tone) {
    case "success": return "var(--status-success)";
    case "warning": return "var(--status-warning)";
    case "accent": return "var(--accent-cyan, var(--brand-primary))";
    default: return "var(--brand-primary)";
  }
}

function formatDateTime(value: string | null): string {
  if (!value) return "--";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString("ko-KR", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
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
  const { data: dashboard } = useEngineDashboard(engineId);
  const eng = ENGINES.find((e) => e.id === engineId);
  const Icon = eng?.icon;
  const status = mapApiStatus(dashboard.status);

  if (engineId === "fde") {
    return <FdeDesignStudio dashboard={dashboard} status={status} />;
  }

  return (
    <section
      data-testid="engine-detail-panel"
      data-dashboard-id={`engine-dashboard-${engineId}`}
      data-engine={engineId}
      className="space-y-4"
    >
      <span data-testid={`engine-dashboard-${engineId}`} className="sr-only">
        {dashboard.name} dashboard
      </span>
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          {Icon && (
            <span
              className="grid h-10 w-10 place-items-center rounded-lg border"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}
            >
              <Icon className="w-5 h-5" style={{ color: "var(--brand-primary)" }} />
            </span>
          )}
          <div>
            <div className="flex items-center gap-2">
              <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
                {dashboard.name || eng?.label || engineId}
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
              {dashboard.description || eng?.description || "알 수 없는 엔진"}
            </p>
          </div>
        </div>
        <Link
          to="/engines"
          className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium"
          style={{ color: "var(--text-secondary)", borderColor: "var(--border-default)" }}
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          목록
        </Link>
      </div>

      {engineId === "sponte" ? (
        <>
          <div
            data-testid="sponte-loop-and-activity"
            className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_340px]"
          >
            <SponteAutonomousLoopDashboard dashboard={dashboard} />
            <EngineActivityPanel dashboard={dashboard} />
          </div>
          <EngineStandardDashboard dashboard={dashboard} hideActivity />
        </>
      ) : (
        <EngineStandardDashboard dashboard={dashboard} />
      )}
    </section>
  );
}

function EngineStandardDashboard({
  dashboard,
  hideActivity = false,
}: {
  dashboard: EngineDashboardResponse;
  hideActivity?: boolean;
}) {
  return (
    <>
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        {dashboard.headline_metrics.map((metric) => (
          <div
            key={metric.label}
            className="rounded-lg border p-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <div className="flex items-center justify-between">
              <span className="text-xs" style={{ color: "var(--text-muted)" }}>
                {metric.label}
              </span>
              <Activity className="h-4 w-4" style={{ color: toneColor(metric.tone) }} />
            </div>
            <div className="mt-2 text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
              {metric.value}
            </div>
            <div className="mt-1 text-xs" style={{ color: "var(--text-secondary)" }}>
              {metric.detail}
            </div>
          </div>
        ))}
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-3 gap-4">
        <div
          className="xl:col-span-2 rounded-lg border p-4 space-y-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <div className="flex items-center justify-between">
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
              운영 파이프라인
            </h3>
            <span className="text-xs" style={{ color: "var(--text-muted)" }}>
              최근 활동 {formatDateTime(dashboard.last_activity)}
            </span>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
            {dashboard.stages.map((stage) => (
              <div key={stage.name} className="rounded-md border p-3" style={{ borderColor: "var(--border-default)" }}>
                <div className="flex items-center justify-between gap-2">
                  <span className="text-sm font-medium" style={{ color: "var(--text-primary)" }}>
                    {stage.name}
                  </span>
                  <span
                    className="h-2 w-2 rounded-full"
                    style={{ backgroundColor: stage.status === "active" ? "var(--status-success)" : "var(--text-muted)" }}
                  />
                </div>
                <div className="mt-3 h-2 rounded-full overflow-hidden" style={{ backgroundColor: "var(--bg-inset)" }}>
                  <div
                    className="h-full rounded-full"
                    style={{
                      width: `${Math.max(0, Math.min(100, stage.progress))}%`,
                      backgroundColor: stage.status === "active" ? "var(--brand-primary)" : "var(--text-muted)",
                    }}
                  />
                </div>
                <p className="mt-2 text-xs" style={{ color: "var(--text-muted)" }}>
                  {stage.detail}
                </p>
              </div>
            ))}
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            {dashboard.assets.map((asset) => (
              <div key={asset.label} className="flex items-start gap-3 rounded-md border p-3" style={{ borderColor: "var(--border-default)" }}>
                <Database className="mt-0.5 h-4 w-4 flex-shrink-0" style={{ color: "var(--brand-primary)" }} />
                <div className="min-w-0">
                  <div className="text-xs" style={{ color: "var(--text-muted)" }}>
                    {asset.label}
                  </div>
                  <div className="truncate text-sm font-medium" style={{ color: "var(--text-primary)" }}>
                    {asset.value}
                  </div>
                  <div className="truncate text-xs" style={{ color: "var(--text-secondary)" }}>
                    {asset.detail}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>

        <aside className="space-y-4">
          {!hideActivity && <EngineActivityPanel dashboard={dashboard} />}
          <EngineRecommendationsPanel dashboard={dashboard} />
        </aside>
      </div>
    </>
  );
}

function EngineActivityPanel({ dashboard }: { dashboard: EngineDashboardResponse }) {
  return (
    <div
      data-testid="engine-activity-panel"
      className="rounded-lg border p-4 space-y-3"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="flex items-center gap-2">
        <GitBranch className="h-4 w-4" style={{ color: "var(--brand-primary)" }} />
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          엔진 활동
        </h3>
      </div>
      <div className="space-y-2">
        {dashboard.activity.length === 0 ? (
          <p className="text-xs" style={{ color: "var(--text-muted)" }}>최근 활동이 없습니다.</p>
        ) : dashboard.activity.map((entry, index) => (
          <div key={`${entry.timestamp}-${index}`} className="border-l pl-3" style={{ borderColor: LOG_COLORS[entry.level] ?? "var(--border-default)" }}>
            <div className="text-xs font-mono" style={{ color: "var(--text-muted)" }}>
              {formatDateTime(entry.timestamp)}
            </div>
            <div className="text-xs" style={{ color: "var(--text-secondary)" }}>
              {entry.message}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function EngineRecommendationsPanel({ dashboard }: { dashboard: EngineDashboardResponse }) {
  return (
    <div
      className="rounded-lg border p-4 space-y-3"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="flex items-center gap-2">
        <Layers className="h-4 w-4" style={{ color: "var(--brand-primary)" }} />
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          운영 제안
        </h3>
      </div>
      <div className="space-y-2">
        {dashboard.recommendations.map((item) => (
          <p key={item} className="rounded-md border px-3 py-2 text-xs" style={{ color: "var(--text-secondary)", borderColor: "var(--border-default)" }}>
            {item}
          </p>
        ))}
      </div>
    </div>
  );
}

function SponteAutonomousLoopDashboard({ dashboard }: { dashboard: EngineDashboardResponse }) {
  const loop = buildSponteLoopData(dashboard);
  const isRunning = loop.status === "RUNNING";
  const elapsedSeconds = useLiveElapsedSeconds(loop.started_at, loop.elapsed_seconds, isRunning);
  const ratio = loop.nodes.find((node) => node.id === "ratio") ?? fallbackLoopNode("ratio");
  const corpus = loop.nodes.find((node) => node.id === "corpus") ?? fallbackLoopNode("corpus");
  const veritas = loop.nodes.find((node) => node.id === "veritas") ?? fallbackLoopNode("veritas");
  const nodes = [
    { ...ratio, x: 245, y: 80, radius: 42 },
    { ...corpus, x: 120, y: 278, radius: 42 },
    { ...veritas, x: 370, y: 278, radius: 42 },
  ];
  const statusTone = loopStatusTone(loop.status);

  return (
    <section
      data-testid="sponte-loop-visualization"
      className={`sponte-loop-shell ${isRunning ? "sponte-loop-running" : ""} rounded-lg border p-4`}
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <style>{`
        @keyframes sponte-node-pulse {
          0%, 100% { opacity: 0.78; stroke-width: 2; }
          50% { opacity: 1; stroke-width: 4; }
        }
        @keyframes sponte-arrow-flow {
          from { stroke-dashoffset: 26; }
          to { stroke-dashoffset: 0; }
        }
        .sponte-loop-running .sponte-node-ring {
          animation: sponte-node-pulse 2.4s ease-in-out infinite;
        }
        .sponte-loop-running .sponte-flow-path {
          animation: sponte-arrow-flow 1.7s linear infinite;
        }
        @media (prefers-reduced-motion: reduce) {
          .sponte-node-ring, .sponte-flow-path {
            animation: none !important;
          }
        }
      `}</style>

      <div className="flex min-w-0 h-full items-center">
        <svg
          data-testid="sponte-loop-svg"
          viewBox="0 0 820 360"
          role="img"
          aria-labelledby="sponte-loop-title sponte-loop-desc"
          className="mx-auto h-auto w-full max-w-[920px]"
          preserveAspectRatio="xMidYMid meet"
        >
          <title id="sponte-loop-title">Sponte autonomous loop</title>
          <desc id="sponte-loop-desc">Ratio, Corpus, Veritas nodes connected by curved arrows with live loop telemetry.</desc>
          <defs>
            <filter id="sponteGlowPurple" x="-70%" y="-70%" width="240%" height="240%">
              <feGaussianBlur stdDeviation="10" result="blur" />
              <feColorMatrix in="blur" type="matrix" values="0.62 0 0 0 0.24 0 0.16 0 0 0.42 0 0 0.9 0 1 0 0 0 0.8 0" />
              <feMerge>
                <feMergeNode />
                <feMergeNode in="SourceGraphic" />
              </feMerge>
            </filter>
            <filter id="sponteGlowBlue" x="-70%" y="-70%" width="240%" height="240%">
              <feGaussianBlur stdDeviation="10" result="blur" />
              <feColorMatrix in="blur" type="matrix" values="0 0 0 0 0.15 0 0.4 0 0 0.68 0 0 0.9 0 1 0 0 0 0.78 0" />
              <feMerge>
                <feMergeNode />
                <feMergeNode in="SourceGraphic" />
              </feMerge>
            </filter>
            <filter id="sponteGlowGreen" x="-70%" y="-70%" width="240%" height="240%">
              <feGaussianBlur stdDeviation="10" result="blur" />
              <feColorMatrix in="blur" type="matrix" values="0 0 0 0 0.12 0 0.7 0 0 0.54 0 0 0.6 0 0.35 0 0 0 0.78 0" />
              <feMerge>
                <feMergeNode />
                <feMergeNode in="SourceGraphic" />
              </feMerge>
            </filter>
            <linearGradient id="ratioVeritasGradient" x1="275" y1="108" x2="342" y2="248" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stopColor="#a855f7" />
              <stop offset="100%" stopColor="#22c55e" />
            </linearGradient>
            <linearGradient id="veritasCorpusGradient" x1="345" y1="305" x2="155" y2="305" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stopColor="#22c55e" />
              <stop offset="100%" stopColor="#38bdf8" />
            </linearGradient>
            <linearGradient id="corpusRatioGradient" x1="148" y1="248" x2="215" y2="108" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stopColor="#38bdf8" />
              <stop offset="100%" stopColor="#a855f7" />
            </linearGradient>
            <marker id="sponteArrowHeadBlue" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M 0 0 L 10 5 L 0 10 z" fill="#38bdf8" />
            </marker>
            <marker id="sponteArrowHeadGreen" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M 0 0 L 10 5 L 0 10 z" fill="#22c55e" />
            </marker>
            <marker id="sponteArrowHeadPurple" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
              <path d="M 0 0 L 10 5 L 0 10 z" fill="#a855f7" />
            </marker>
          </defs>

          <rect x="8" y="8" width="804" height="344" rx="24" fill="var(--bg-base)" stroke="var(--border-default)" />

          <g data-testid="sponte-flow-layer">
            <path className="sponte-flow-path" d="M 275 108 C 400 120, 440 200, 342 248" fill="none" stroke="url(#ratioVeritasGradient)" strokeWidth="4" strokeLinecap="round" strokeDasharray="9 11" markerEnd="url(#sponteArrowHeadGreen)" />
            <path className="sponte-flow-path" d="M 345 305 C 290 358, 210 358, 155 305" fill="none" stroke="url(#veritasCorpusGradient)" strokeWidth="4" strokeLinecap="round" strokeDasharray="9 11" markerEnd="url(#sponteArrowHeadBlue)" />
            <path className="sponte-flow-path" d="M 148 248 C 50 200, 80 120, 215 108" fill="none" stroke="url(#corpusRatioGradient)" strokeWidth="4" strokeLinecap="round" strokeDasharray="8 12" markerEnd="url(#sponteArrowHeadPurple)" />
          </g>

          <g data-testid="sponte-node-layer">
            {nodes.map((node) => (
              <SponteSvgNode key={node.id} node={node} />
            ))}
          </g>

          <g data-testid="sponte-center-layer" transform="translate(245 200)" textAnchor="middle">
            <text y="-12" fontSize="34" fontWeight="700" fill="var(--text-primary)">∞</text>
            <text y="12" fontSize="9.5" fontWeight="700" fill="var(--text-primary)">NEVER-STOP LOOP</text>
            <text y="29" fontSize="8.5" fill="var(--text-muted)">Cycle #{formatCount(loop.current_cycle)}</text>
          </g>

          <foreignObject data-testid="sponte-status-layer" x="535" y="36" width="252" height="288">
            <div
              xmlns="http://www.w3.org/1999/xhtml"
              data-testid="sponte-loop-status-panel"
              className="flex h-full flex-col justify-between rounded-md border p-3"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}
            >
              <div>
                <div className="flex items-center justify-between gap-2">
                  <h3 className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>
                    Sponte Loop
                  </h3>
                  <span className="inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[10px] font-semibold" style={{ color: statusTone, backgroundColor: `color-mix(in srgb, ${statusTone} 14%, transparent)` }}>
                    <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: statusTone }} />
                    {loop.status}
                  </span>
                </div>

                <dl className="mt-3 space-y-2.5 text-xs">
                  <SponteTelemetryRow label="현재 사이클" value={`#${formatCount(loop.current_cycle)}`} />
                  <SponteTelemetryRow label="시작 시간" value={formatDateTimeFull(loop.started_at)} />
                  <SponteTelemetryRow label="경과 시간" value={formatElapsed(elapsedSeconds)} />
                  <SponteTelemetryRow label="루프 상태" value={loop.status} valueColor={statusTone} />
                </dl>
              </div>

              <div className="mt-4 space-y-2">
                {nodes.map((node) => (
                  <div key={node.id} className="flex items-center justify-between gap-2 text-[11px]">
                    <span className="inline-flex items-center gap-1.5" style={{ color: "var(--text-secondary)" }}>
                      <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: nodeColor(node.id) }} />
                      {node.label}
                    </span>
                    <span className="font-mono" style={{ color: "var(--text-primary)" }}>
                      {formatCount(node.total)}
                      <span className="ml-1.5" style={{ color: node.delta >= 0 ? "var(--status-success)" : "var(--status-danger)" }}>
                        {formatDelta(node.delta)}
                      </span>
                    </span>
                  </div>
                ))}
              </div>
            </div>
          </foreignObject>
        </svg>
      </div>
    </section>
  );
}

function SponteSvgNode({
  node,
}: {
  node: EngineLoopNode & { x: number; y: number; radius: number };
}) {
  const color = nodeColor(node.id);

  return (
    <g data-testid={`sponte-node-${node.id}`} transform={`translate(${node.x} ${node.y})`} textAnchor="middle">
      <circle r={node.radius + 16} fill={color} opacity="0.08" filter={`url(#${nodeGlowId(node.id)})`} />
      <circle r={node.radius} fill="var(--bg-surface)" stroke={color} strokeWidth="2.5" filter={`url(#${nodeGlowId(node.id)})`} />
      <circle className="sponte-node-ring" r={node.radius - 10} fill="none" stroke={color} strokeWidth="2" opacity="0.74" />
      <text y="-15" fontSize="12.5" fontWeight="700" fill="var(--text-primary)">{node.label}</text>
      <text y="-1" fontSize="7.5" fill="var(--text-muted)">{node.role}</text>
      <text y="18" fontSize="16" fontWeight="700" fill={color}>{formatCount(node.total)}</text>
      <text y="32" fontSize="8.5" fontWeight="700" fill={node.delta >= 0 ? "var(--status-success)" : "var(--status-danger)"}>
        {formatDelta(node.delta)}
      </text>
    </g>
  );
}

function SponteTelemetryRow({
  label,
  value,
  valueColor = "var(--text-primary)",
}: {
  label: string;
  value: string;
  valueColor?: string;
}) {
  return (
    <div className="flex items-center justify-between gap-4 border-b pb-2" style={{ borderColor: "var(--border-default)" }}>
      <dt style={{ color: "var(--text-muted)" }}>{label}</dt>
      <dd className="text-right font-mono text-xs font-semibold" style={{ color: valueColor }}>{value}</dd>
    </div>
  );
}

function buildSponteLoopData(dashboard: EngineDashboardResponse): EngineAutonomousLoop {
  if (dashboard.autonomous_loop) {
    return {
      ...dashboard.autonomous_loop,
      nodes: normalizeLoopNodes(dashboard.autonomous_loop.nodes),
    };
  }

  const ratioTotal = metricNumber(dashboard, "누적 가설") || assetNumber(dashboard, "가설풀");
  const corpusTotal = metricNumber(dashboard, "실험") || assetNumber(dashboard, "실험현황");
  const veritasTotal = metricNumber(dashboard, "판정") || assetNumber(dashboard, "판정결과");
  const status = dashboard.status === "running" ? "RUNNING" : dashboard.status === "offline" ? "OFFLINE" : "STOPPED";

  return {
    current_cycle: Math.max(corpusTotal, veritasTotal),
    started_at: dashboard.last_activity,
    elapsed_seconds: dashboard.uptime_seconds,
    status,
    nodes: normalizeLoopNodes([
      { id: "ratio", label: "Ratio", role: "가설 생성", total: ratioTotal, delta: 0, tone: "purple" },
      { id: "corpus", label: "Corpus", role: "실험 실행", total: corpusTotal, delta: 0, tone: "blue" },
      { id: "veritas", label: "Veritas", role: "진실 판정", total: veritasTotal, delta: 0, tone: "green" },
    ]),
  };
}

function normalizeLoopNodes(nodes: EngineLoopNode[]): EngineLoopNode[] {
  const required = ["ratio", "corpus", "veritas"] as const;
  return required.map((id) => nodes.find((node) => node.id === id) ?? fallbackLoopNode(id));
}

function fallbackLoopNode(id: "ratio" | "corpus" | "veritas"): EngineLoopNode {
  return ({
    ratio: { id: "ratio", label: "Ratio", role: "가설 생성", total: 0, delta: 0, tone: "purple" },
    corpus: { id: "corpus", label: "Corpus", role: "실험 실행", total: 0, delta: 0, tone: "blue" },
    veritas: { id: "veritas", label: "Veritas", role: "진실 판정", total: 0, delta: 0, tone: "green" },
  })[id];
}

function useLiveElapsedSeconds(startedAt: string | null, initialElapsed: number, isRunning: boolean): number {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    if (!isRunning) return;
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [isRunning, startedAt]);

  if (!isRunning || !startedAt) return initialElapsed;
  const startMs = Date.parse(startedAt);
  if (Number.isNaN(startMs)) return initialElapsed;
  return Math.max(initialElapsed, Math.floor((now - startMs) / 1000));
}

function metricNumber(dashboard: EngineDashboardResponse, label: string): number {
  const metric = dashboard.headline_metrics.find((item) => item.label === label);
  return metric ? parseMetricNumber(metric.value) : 0;
}

function assetNumber(dashboard: EngineDashboardResponse, label: string): number {
  const asset = dashboard.assets.find((item) => item.label === label);
  return asset ? parseMetricNumber(asset.value) : 0;
}

function parseMetricNumber(value: string): number {
  const verdictMatch = value.match(/K(\d+)\/D(\d+)\/C(\d+)/i);
  if (verdictMatch) {
    return verdictMatch.slice(1).reduce((sum, item) => sum + Number(item), 0);
  }
  const numeric = value.replace(/[^\d.-]/g, "");
  return numeric ? Number(numeric) : 0;
}

function nodeColor(id: string): string {
  return ({
    ratio: "#a855f7",
    corpus: "#38bdf8",
    veritas: "#22c55e",
  } as Record<string, string>)[id] ?? "var(--brand-primary)";
}

function nodeGlowId(id: string): string {
  return ({
    ratio: "sponteGlowPurple",
    corpus: "sponteGlowBlue",
    veritas: "sponteGlowGreen",
  } as Record<string, string>)[id] ?? "sponteGlowBlue";
}

function loopStatusTone(status: string): string {
  return ({
    RUNNING: "var(--status-success)",
    STOPPED: "var(--text-muted)",
    OFFLINE: "var(--status-danger)",
  } as Record<string, string>)[status] ?? "var(--status-warning)";
}

function formatCount(value: number): string {
  return Math.max(0, Math.round(value)).toLocaleString("en-US");
}

function formatDelta(value: number): string {
  const rounded = Math.round(value);
  return `${rounded >= 0 ? "+" : ""}${rounded.toLocaleString("en-US")}`;
}

function formatElapsed(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const rest = seconds % 60;
  if (hours > 0) return `${hours}h ${String(minutes).padStart(2, "0")}m ${String(rest).padStart(2, "0")}s`;
  return `${minutes}m ${String(rest).padStart(2, "0")}s`;
}

function formatDateTimeFull(value: string | null): string {
  if (!value) return "--";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString("sv-SE").replace("T", " ");
}

function FdeDesignStudio({
  dashboard,
  status,
}: {
  dashboard: ReturnType<typeof useEngineDashboard>["data"];
  status: EngineStatus;
}) {
  const { data: fdeData } = useFdePrototypes();
  const prototypes = fdeData?.prototypes ?? [];
  const selectedPrototype = prototypes[0] ?? null;
  const variantTotal = prototypes.reduce((sum, proto) => sum + proto.variant_count, 0);
  const briefTotal = prototypes.reduce((sum, proto) => sum + proto.brief_count, 0);
  const readyTotal = prototypes.reduce(
    (sum, proto) => sum + proto.variants.filter((variant) => variant.has_index).length,
    0,
  );
  const gateRows = [
    ["1", "Triage", "서비스 분류", "디자인 트랙/금기 확정"],
    ["1.5", "Domain Guide", "도메인 가이드", "에센스와 시연 포인트"],
    ["2", "Architect", "UX/UI 전략", "화면 구조와 킬러 디테일"],
    ["3", "Palette", "팔레트 선택", "토큰과 문서화 모드"],
    ["4", "Brief", "승인 저장", "APPROVED 마커 포함"],
  ];

  return (
    <section
      data-testid="engine-detail-panel"
      data-testid-fde="fde-design-studio"
      data-engine="fde"
      className="space-y-4"
    >
      <span data-testid="engine-dashboard-fde" className="sr-only">
        FDE design studio dashboard
      </span>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <span
            className="grid h-10 w-10 place-items-center rounded-lg border"
            style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          >
            <Palette className="w-5 h-5" style={{ color: "var(--brand-primary)" }} />
          </span>
          <div>
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
                FDE 디자인 스튜디오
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
              <code
                className="rounded border px-2 py-0.5 text-xs"
                style={{ borderColor: "var(--border-default)", color: "var(--brand-primary)" }}
              >
                gido:fde:brainstorm
              </code>
            </div>
            <p className="text-sm" style={{ color: "var(--text-muted)" }}>
              디자인 브리프, variant, 프리뷰 검증을 한 화면에서 관리합니다.
            </p>
          </div>
        </div>
        <Link
          to="/engines"
          className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-xs font-medium"
          style={{ color: "var(--text-secondary)", borderColor: "var(--border-default)" }}
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          목록
        </Link>
      </div>

      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        {[
          { label: "프로토타입", value: String(prototypes.length || dashboard.headline_metrics[0]?.value || 0), detail: "디자인 작업공간", icon: LayoutGrid },
          { label: "Variant", value: String(variantTotal || dashboard.headline_metrics[1]?.value || 0), detail: "시각 방향 대안", icon: Layers },
          { label: "Design Brief", value: String(briefTotal || dashboard.headline_metrics[2]?.value || 0), detail: "Gate 승인 산출물", icon: FileText },
          { label: "Preview Ready", value: String(readyTotal || dashboard.headline_metrics[3]?.value || 0), detail: "index.html 포함", icon: Monitor },
        ].map((metric) => {
          const Icon = metric.icon;
          return (
            <div
              key={metric.label}
              className="rounded-lg border p-4"
              style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
            >
              <div className="flex items-center justify-between">
                <span className="text-xs" style={{ color: "var(--text-muted)" }}>{metric.label}</span>
                <Icon className="h-4 w-4" style={{ color: "var(--brand-primary)" }} />
              </div>
              <div className="mt-2 text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
                {metric.value}
              </div>
              <div className="mt-1 text-xs" style={{ color: "var(--text-secondary)" }}>{metric.detail}</div>
            </div>
          );
        })}
      </div>

      <div
        className="rounded-lg border p-3"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
      >
        <div className="grid grid-cols-1 md:grid-cols-[1fr_150px_150px_150px_120px] gap-2">
          <label className="flex h-10 items-center gap-2 rounded-md border px-3" style={{ borderColor: "var(--border-default)" }}>
            <SlidersHorizontal className="h-4 w-4" style={{ color: "var(--text-muted)" }} />
            <span className="text-xs" style={{ color: "var(--text-muted)" }}>
              디자인 브리프, variant, 도메인 검색
            </span>
          </label>
          {["플랫폼 전체", "문서화 모드", "팔레트 전체", "Gate 적용"].map((label) => (
            <button
              key={label}
              type="button"
              className="h-10 rounded-md border px-3 text-xs text-left"
              style={{ borderColor: "var(--border-default)", color: "var(--text-secondary)" }}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-[minmax(0,1fr)_320px] gap-4">
        <div
          className="rounded-lg border overflow-hidden"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <div className="flex items-center justify-between border-b px-4 py-3" style={{ borderColor: "var(--border-default)" }}>
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
              디자인 프로토타입 목록
            </h3>
            <span className="text-xs" style={{ color: "var(--text-muted)" }}>
              총 {prototypes.length}개
            </span>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full min-w-[760px] text-left text-xs">
              <thead style={{ color: "var(--text-muted)", backgroundColor: "var(--bg-inset)" }}>
                <tr>
                  {["프로토타입", "BRIEF", "Variant", "Ready", "Brainstorm Gate", "액션"].map((head) => (
                    <th key={head} className="px-4 py-3 font-medium">{head}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {(prototypes.length > 0 ? prototypes : fallbackFdePrototypes()).map((proto) => (
                  <tr key={proto.name} className="border-t" style={{ borderColor: "var(--border-default)" }}>
                    <td className="px-4 py-3 font-medium" style={{ color: "var(--text-primary)" }}>{proto.name}</td>
                    <td className="px-4 py-3" style={{ color: "var(--text-secondary)" }}>{proto.brief_count}</td>
                    <td className="px-4 py-3" style={{ color: "var(--text-secondary)" }}>{proto.variant_count}</td>
                    <td className="px-4 py-3">
                      <span style={{ color: proto.variants.some((variant) => variant.has_index) ? "var(--status-success)" : "var(--status-warning)" }}>
                        {proto.variants.filter((variant) => variant.has_index).length}
                      </span>
                    </td>
                    <td className="px-4 py-3">
                      <span className="rounded px-2 py-1" style={{ backgroundColor: "var(--status-success-bg)", color: "var(--status-success)" }}>
                        BRIEF 중심
                      </span>
                    </td>
                    <td className="px-4 py-3">
                      <button
                        type="button"
                        className="inline-flex h-8 w-8 items-center justify-center rounded-md border"
                        style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                        aria-label={`${proto.name} preview`}
                      >
                        <Eye className="h-4 w-4" />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>

        <aside className="space-y-4">
          <div
            className="rounded-lg border p-4 space-y-3"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <div className="flex items-center justify-between gap-2">
              <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>선택 프로토타입</h3>
              <span className="text-xs" style={{ color: "var(--brand-primary)" }}>{selectedPrototype?.name ?? "sample"}</span>
            </div>
            <dl className="space-y-2 text-xs">
              {[
                ["서비스 성격", "고객 시연용 디자인 프로토타입"],
                ["명령", "/gido:fde:brainstorm"],
                ["권장 흐름", "brainstorm → generate → serve"],
                ["문서 규칙", "APPROVED 마커 + 팔레트 + 문서화 모드"],
              ].map(([label, value]) => (
                <div key={label} className="flex justify-between gap-3">
                  <dt style={{ color: "var(--text-muted)" }}>{label}</dt>
                  <dd className="text-right" style={{ color: "var(--text-secondary)" }}>{value}</dd>
                </div>
              ))}
            </dl>
          </div>

          <div
            className="rounded-lg border p-4 space-y-3"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>Brainstorm Gate</h3>
            <div className="space-y-2">
              {gateRows.map(([step, name, title, detail]) => (
                <div key={step} className="flex gap-3 rounded-md border p-2" style={{ borderColor: "var(--border-default)" }}>
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0" style={{ color: "var(--status-success)" }} />
                  <div>
                    <div className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>
                      {step}. {name} · {title}
                    </div>
                    <div className="text-xs" style={{ color: "var(--text-muted)" }}>{detail}</div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </aside>
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-3 gap-4">
        {[
          ["디자인 브리프 품질", "Gate 4 승인 전 구현 금지", briefTotal],
          ["Variant 차별화", "레이아웃/팔레트/내비게이션 분리", variantTotal],
          ["프리뷰 준비율", "브라우저 시연 가능한 산출물", readyTotal],
        ].map(([title, detail, value]) => (
          <div key={title} className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
            <div className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>{title}</div>
            <div className="mt-3 flex items-end gap-1 h-16" aria-hidden="true">
              {[36, 52, 44, 68, 72, 58, 86, 74].map((height, index) => (
                <span
                  key={index}
                  className="flex-1 rounded-sm"
                  style={{
                    height: `${Math.min(100, height + Number(value) * 2)}%`,
                    backgroundColor: index % 3 === 0 ? "var(--brand-primary)" : index % 3 === 1 ? "var(--status-success)" : "var(--status-warning)",
                  }}
                />
              ))}
            </div>
            <p className="mt-3 text-xs" style={{ color: "var(--text-muted)" }}>{detail}</p>
          </div>
        ))}
      </div>
    </section>
  );
}

function fallbackFdePrototypes(): FdePrototype[] {
  return [
    {
      name: "design-brief-sample",
      variants: [{ id: "variant-a", has_index: true }],
      briefs: ["YYYY-MM-DD-BRIEF.md"],
      variant_count: 1,
      brief_count: 1,
    },
  ];
}
