import { useState } from "react";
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
import type { EngineDashboardResponse, EngineDashboardStage } from "@/api/engines";
import type { FdePrototype } from "@/api/fde";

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

      {engineId !== "sponte" && (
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
      )}

      {engineId === "sponte" && (
        <>
          <SponteOperationalSnapshot dashboard={dashboard} />
          <SponteLoopVisualization dashboard={dashboard} />
        </>
      )}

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
          <div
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
        </aside>
      </div>
    </section>
  );
}

const SPONTE_LOOP_PHASES = [
  {
    id: "ratio",
    label: "Ratio",
    subtitle: "가설 생성",
    source: "Goal",
    tone: "var(--brand-primary)",
    detail: "목표와 가설이 충분한지 확인합니다.",
  },
  {
    id: "corpus",
    label: "Corpus",
    subtitle: "실험 실행",
    source: "Experiment",
    tone: "var(--status-success)",
    detail: "실험 세션이 실제 코드/스펙 변경으로 연결되는지 봅니다.",
  },
  {
    id: "veritas",
    label: "Veritas",
    subtitle: "판정/학습",
    source: "Metric",
    tone: "var(--status-warning)",
    detail: "메트릭과 리포트로 성공/폐기 판단을 남깁니다.",
  },
] as const;

function SponteOperationalSnapshot({ dashboard }: { dashboard: EngineDashboardResponse }) {
  const hypothesisStage = findSponteStage(dashboard.stages, "Goal");
  const experimentStage = findSponteStage(dashboard.stages, "Experiment") ?? findSponteStage(dashboard.stages, "Corpus");
  const metricStage = findSponteStage(dashboard.stages, "Metric") ?? findSponteStage(dashboard.stages, "Veritas");
  const reportStage = findSponteStage(dashboard.stages, "Report");
  const verdictProgress = Math.round(((metricStage?.progress ?? 0) + (reportStage?.progress ?? metricStage?.progress ?? 0)) / 2);
  const hypothesisMetric = findDashboardMetric(dashboard, ["가설", "hypothesis", "ratio"]);
  const improvementMetric = findDashboardMetric(dashboard, ["개선", "improvement", "keep"]);
  const experimentMetric = findDashboardMetric(dashboard, ["실험", "experiment", "corpus"]);
  const verdictMetric = findDashboardMetric(dashboard, ["판정", "verdict", "veritas"]);
  const hypothesisPool = findDashboardAsset(dashboard, ["가설", "hypothesis", "goal", "pool"]);

  const cards = [
    {
      label: "누적 가설",
      value: hypothesisMetric?.value ?? `${hypothesisStage?.progress ?? 0}%`,
      detail: hypothesisMetric?.detail ?? hypothesisStage?.detail ?? "Ratio 입력 후보를 집계합니다.",
      icon: FileText,
      tone: "var(--brand-primary)",
    },
    {
      label: "누적 개선",
      value: improvementMetric?.value ?? String(dashboard.recommendations.length),
      detail: improvementMetric?.detail ?? "KEEP/적용 제안으로 남은 개선 항목입니다.",
      icon: CheckCircle2,
      tone: "var(--status-success)",
    },
    {
      label: "가설풀",
      value: hypothesisPool?.value ?? (hypothesisStage?.status === "active" ? "활성" : "대기"),
      detail: hypothesisPool?.detail ?? "검증 전 후보와 성공 기준을 관리합니다.",
      icon: Layers,
      tone: "var(--accent-cyan, var(--brand-primary))",
    },
    {
      label: "실험 현황",
      value: experimentMetric?.value ?? (experimentStage ? `${experimentStage.progress}%` : dashboard.status.toUpperCase()),
      detail: experimentMetric?.detail ?? experimentStage?.detail ?? "Corpus 실행과 변경 증거를 추적합니다.",
      icon: Activity,
      tone: "var(--status-warning)",
    },
    {
      label: "판정 결과",
      value: verdictMetric?.value ?? `${verdictProgress}%`,
      detail: verdictMetric?.detail ?? "Veritas 리포트와 keep/discard 결론입니다.",
      icon: Eye,
      tone: "var(--text-secondary)",
    },
  ];

  return (
    <section
      data-testid="sponte-operational-snapshot"
      className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5"
    >
      {cards.map((card) => {
        const Icon = card.icon;
        return (
          <div
            key={card.label}
            className="rounded-lg border p-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs" style={{ color: "var(--text-muted)" }}>{card.label}</span>
              <span style={{ color: card.tone }}>
                <Icon className="h-4 w-4" />
              </span>
            </div>
            <div className="mt-2 truncate text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
              {card.value}
            </div>
            <p className="mt-1 line-clamp-1 text-xs" style={{ color: "var(--text-secondary)" }}>
              {card.detail}
            </p>
          </div>
        );
      })}
    </section>
  );
}

function SponteLoopVisualization({ dashboard }: { dashboard: EngineDashboardResponse }) {
  const phases = SPONTE_LOOP_PHASES.map((phase) => {
    const stage = findSponteStage(dashboard.stages, phase.source);
    return {
      ...phase,
      progress: stage?.progress ?? 0,
      status: stage?.status ?? "pending",
      evidence: stage?.detail ?? "근거 없음",
    };
  });
  const reportStage = findSponteStage(dashboard.stages, "Report");
  const veritasIndex = phases.findIndex((phase) => phase.id === "veritas");
  if (veritasIndex >= 0 && reportStage) {
    phases[veritasIndex] = {
      ...phases[veritasIndex],
      progress: Math.round((phases[veritasIndex].progress + reportStage.progress) / 2),
      evidence: `${phases[veritasIndex].evidence} · ${reportStage.detail}`,
    };
  }
  const activePhase = phases.find((phase) => phase.status === "active") ?? phases[0];
  const bottleneck = phases.reduce((min, phase) => phase.progress < min.progress ? phase : min, phases[0]);
  const averageProgress = Math.round(phases.reduce((sum, phase) => sum + phase.progress, 0) / phases.length);
  const nextAction = sponteNextAction(bottleneck.id);
  const loopPoints = [
    { x: 18, y: 58 },
    { x: 50, y: 16 },
    { x: 82, y: 58 },
  ];

  return (
    <section
      data-testid="sponte-loop-visualization"
      className="rounded-lg border p-4 space-y-3"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
            Sponte 루프 시각화
          </h3>
          <p className="mt-1 text-xs" style={{ color: "var(--text-muted)" }}>
            Ratio → Corpus → Veritas 흐름을 진행률, 병목, 다음 액션으로 분해합니다.
          </p>
        </div>
        <div className="grid grid-cols-3 gap-2 text-right">
          <LoopStat label="전체 진행" value={`${averageProgress}%`} />
          <LoopStat label="현재 단계" value={activePhase.label} />
          <LoopStat label="병목" value={bottleneck.label} />
        </div>
      </div>

      <div className="grid gap-3 xl:grid-cols-[minmax(320px,0.95fr)_minmax(300px,1fr)]">
        <div
          className="relative min-h-[210px] rounded-lg border p-3"
          style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}
        >
          <svg aria-hidden="true" className="absolute inset-0 h-full w-full" viewBox="0 0 100 74" preserveAspectRatio="none">
            <defs>
              <marker id="sponte-loop-arrow" markerHeight="5" markerWidth="5" orient="auto" refX="4" refY="2.5">
                <path d="M0,0 L5,2.5 L0,5 Z" fill="var(--brand-primary)" />
              </marker>
            </defs>
            <path
              d="M 24 51 C 28 25, 40 13, 50 13 C 60 13, 72 25, 76 51"
              fill="none"
              markerEnd="url(#sponte-loop-arrow)"
              stroke="var(--brand-primary)"
              strokeOpacity="0.7"
              strokeWidth="1.2"
            />
            <path
              d="M 75 60 C 60 76, 39 76, 25 60"
              fill="none"
              markerEnd="url(#sponte-loop-arrow)"
              stroke="var(--status-success)"
              strokeOpacity="0.7"
              strokeWidth="1.2"
            />
          </svg>

          {phases.map((phase, index) => {
            const point = loopPoints[index];
            return (
              <div
                key={phase.id}
                className="absolute w-[9.5rem] -translate-x-1/2 -translate-y-1/2 rounded-lg border p-2.5 shadow-sm"
                style={{
                  left: `${point.x}%`,
                  top: `${point.y}%`,
                  borderColor: phase.id === activePhase.id ? phase.tone : "var(--border-default)",
                  backgroundColor: "var(--bg-surface)",
                }}
              >
                <div className="flex items-center justify-between gap-2">
                  <div>
                    <div className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
                      {phase.label}
                    </div>
                    <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                      {phase.subtitle}
                    </div>
                  </div>
                  <span
                    className="rounded px-2 py-0.5 text-[11px] font-semibold"
                    style={{ color: phase.tone, backgroundColor: `color-mix(in srgb, ${phase.tone} 14%, transparent)` }}
                  >
                    {phase.progress}%
                  </span>
                </div>
                <div className="mt-3 h-2 overflow-hidden rounded-full" style={{ backgroundColor: "var(--bg-inset)" }}>
                  <div className="h-full rounded-full" style={{ width: `${phase.progress}%`, backgroundColor: phase.tone }} />
                </div>
                <p className="mt-2 line-clamp-1 text-[11px] leading-4" style={{ color: "var(--text-secondary)" }}>
                  {phase.evidence}
                </p>
              </div>
            );
          })}

          <div
            className="absolute left-1/2 top-[58%] w-[11rem] -translate-x-1/2 -translate-y-1/2 rounded-lg border p-2.5 text-center"
            style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}
          >
            <div className="text-[11px] uppercase tracking-wide" style={{ color: "var(--text-muted)" }}>
              Never-stop Loop
            </div>
            <div className="mt-1 text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
              {dashboard.status === "running" ? "RUNNING" : dashboard.status === "idle" ? "IDLE" : "OFFLINE"}
            </div>
            <div className="mt-1 text-xs" style={{ color: "var(--text-muted)" }}>
              마지막 활동 {formatDateTime(dashboard.last_activity)}
            </div>
          </div>
        </div>

        <div className="grid gap-3 md:grid-cols-3 xl:grid-cols-1">
          <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}>
            <div className="text-xs" style={{ color: "var(--text-muted)" }}>현재 병목</div>
            <div className="mt-1 text-lg font-semibold" style={{ color: "var(--text-primary)" }}>
              {bottleneck.label} · {bottleneck.subtitle}
            </div>
            <p className="mt-2 text-xs leading-5" style={{ color: "var(--text-secondary)" }}>
              {bottleneck.detail} 현재 근거: {bottleneck.evidence}
            </p>
          </div>

          <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}>
            <div className="text-xs" style={{ color: "var(--text-muted)" }}>다음 액션</div>
            <div className="mt-1 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
              {nextAction.title}
            </div>
            <p className="mt-2 text-xs leading-5" style={{ color: "var(--text-secondary)" }}>
              {nextAction.body}
            </p>
          </div>

          <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}>
            <div className="mb-3 flex items-center justify-between gap-2">
              <span className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>루프 증거</span>
              <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>{dashboard.activity.length} events</span>
            </div>
            <div className="space-y-2">
              {dashboard.activity.slice(0, 3).map((entry, index) => (
                <div key={`${entry.timestamp}-${index}`} className="flex gap-2 text-xs">
                  <span className="mt-1 h-2 w-2 shrink-0 rounded-full" style={{ backgroundColor: LOG_COLORS[entry.level] ?? "var(--brand-primary)" }} />
                  <span className="min-w-12 font-mono" style={{ color: "var(--text-muted)" }}>{formatDateTime(entry.timestamp)}</span>
                  <span className="line-clamp-1" style={{ color: "var(--text-secondary)" }}>{entry.message}</span>
                </div>
              ))}
              {dashboard.activity.length === 0 && (
                <p className="text-xs" style={{ color: "var(--text-muted)" }}>루프 활동 근거가 아직 없습니다.</p>
              )}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

function LoopStat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>{label}</div>
      <div className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>{value}</div>
    </div>
  );
}

function findSponteStage(stages: EngineDashboardStage[], source: string): EngineDashboardStage | undefined {
  const needle = source.toLowerCase();
  return stages.find((stage) => stage.name.toLowerCase().includes(needle));
}

function findDashboardMetric(dashboard: EngineDashboardResponse, needles: string[]) {
  return dashboard.headline_metrics.find((metric) => {
    const haystack = `${metric.label} ${metric.detail}`.toLowerCase();
    return needles.some((needle) => haystack.includes(needle.toLowerCase()));
  });
}

function findDashboardAsset(dashboard: EngineDashboardResponse, needles: string[]) {
  return dashboard.assets.find((asset) => {
    const haystack = `${asset.label} ${asset.detail} ${asset.value}`.toLowerCase();
    return needles.some((needle) => haystack.includes(needle.toLowerCase()));
  });
}

function sponteNextAction(phaseId: string): { title: string; body: string } {
  switch (phaseId) {
    case "ratio":
      return {
        title: "가설과 성공 기준을 먼저 고정",
        body: "goal.md와 우선순위를 보강하고, 실험 전 판정 가능한 수치 기준을 추가하세요.",
      };
    case "corpus":
      return {
        title: "실험 세션을 코드/스펙 변경으로 연결",
        body: "session.md의 실행 항목을 실제 변경 파일과 테스트 증거로 매핑하세요.",
      };
    default:
      return {
        title: "Veritas 판정과 리포트 작성",
        body: "metric.toml 결과를 기준으로 keep/discard를 기록하고 다음 Ratio 입력으로 되돌리세요.",
      };
  }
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
