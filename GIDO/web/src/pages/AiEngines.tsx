import { useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { useParams, Link } from "react-router-dom";
import * as d3 from "d3";
import { Card } from "@/components/ui/card";
import { FdeDashboard } from "@/components/fde/FdeDashboard";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CircularProgress } from "@/components/charts/CircularProgress";
import {
  Activity,
  ArrowLeft,
  Zap,
  Brain,
  Clock,
  Database,
  GitBranch,
  Hash,
  Hourglass,
  Infinity as InfinityIcon,
  Link2,
  Layers,
  Palette,
  RefreshCw,
  Scale,
  ShieldCheck,
} from "lucide-react";
import ReactFlow from "reactflow";
import type { Node, Edge } from "reactflow";
import { Background, Controls } from "reactflow";
import "reactflow/dist/style.css";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useEngineMetrics } from "@/hooks/useEngineMetrics";
import { useEngineConfig, useUpdateEngineConfig } from "@/hooks/useEngineConfig";
import { useEngineLogs } from "@/hooks/useEngineLogs";
import { useEngineDashboard } from "@/hooks/useEngineDashboard";
import { useSystemResources } from "@/hooks/useSystemResources";
import { useAutonomousMode } from "@/hooks/useAutonomousMode";
import { copulaApi, type GraphResponse } from "@/api/copula";
import type { EngineAutonomousLoop, EngineDashboardResponse, EngineLoopNode } from "@/api/engines";

const EMPTY_GRAPH: GraphResponse = { nodes: [], edges: [], communities: [], health_score: 0, stats: { total_nodes: 0, total_edges: 0, total_communities: 0, nodes_by_type: {}, edges_by_type: {} } };

function useKnowledgeGraph() {
  const query = useQuery({
    queryKey: ["copula-graph"],
    queryFn: () => copulaApi.graph(),
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? EMPTY_GRAPH, isFallback: !query.data };
}

const ENGINES = [
  { id: "sponte", label: "Sponte", icon: Zap, description: "자율 실험 루프 엔진" },
  { id: "muse", label: "MUSE", icon: Brain, description: "자기 개선 패턴 엔진" },
  { id: "copula", label: "Copula", icon: Link2, description: "멀티 에이전트 협업 프레임워크" },
  { id: "fde", label: "FDE", icon: Palette, description: "프론트엔드 디자인 엔진" },
] as const;

type EngineStatus = "활성" | "대기" | "제한" | "오프라인";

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

  if (engine === "fde") {
    return (
      <div data-testid="view-root" data-view="engines" className="min-h-full">
        <EngineDetailPanel engineId={engine} />
      </div>
    );
  }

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
  const { data: statusData } = useEnginesStatus();

  const statusMap = Object.fromEntries(
    statusData.engines.map((e) => [e.name.toLowerCase(), mapApiStatus(e.status)]),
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
  const { data: metrics, isFallback } = useEngineMetrics();

  const formatTokens = (n: number) => n >= 1_000_000 ? `${(n / 1_000_000).toFixed(1)}M` : n.toLocaleString();

  const kpis = [
    { label: "토큰", value: isFallback ? "--" : formatTokens(metrics.tokens), delta: "", icon: "Hash" },
    { label: "태스크", value: isFallback ? "--" : String(metrics.tasks), delta: "", icon: "ListTodo" },
    { label: "추론", value: isFallback ? "--" : String(metrics.inferences), delta: "", icon: "Cpu" },
    { label: "지연 시간", value: isFallback ? "--" : `${metrics.latency_ms}ms`, delta: "", icon: "Timer" },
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
  const { data: graphData, isFallback: graphIsFallback, isError: graphIsError } = useKnowledgeGraph();

  const nodes = graphResponseToFlowNodes(graphData);
  const edges = graphResponseToFlowEdges(graphData);
  const fallbackGaugeProps = sysIsFallback
    ? { color: "var(--border-subtle)", valueLabel: "--" }
    : {};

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
          {graphIsFallback && graphIsError && (
            <div
              role="status"
              data-testid="knowledge-graph-api-unavailable"
              className="mx-3 mt-3 rounded border px-3 py-2 text-xs"
              style={{
                borderColor: "var(--status-warning)",
                backgroundColor: "color-mix(in srgb, var(--status-warning) 10%, transparent)",
                color: "var(--text-secondary)",
              }}
            >
              Copula graph API 데이터를 가져오지 못해 지식 그래프를 비워 둡니다.
            </div>
          )}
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
          {...fallbackGaugeProps}
        />
        <CircularProgress
          value={sysIsFallback ? 0 : sysData.cpu_percent}
          label="CPU"
          subtitle={sysIsFallback ? "--" : `${sysData.cpu_percent}%`}
          {...fallbackGaugeProps}
        />
        <CircularProgress
          value={sysIsFallback ? 0 : Math.min(100, (sysData.network_mbps / 1000) * 100)}
          label="네트워크"
          subtitle={sysIsFallback ? "--" : `${sysData.network_mbps} Mbps`}
          {...fallbackGaugeProps}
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
  const { data: config, isFallback } = useEngineConfig();
  const updateConfig = useUpdateEngineConfig();

  const handleSave = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const formData = new FormData(event.currentTarget);
    const model = String(formData.get("model") ?? config.model);
    const temperature = Number(formData.get("temperature") ?? config.temperature);
    const maxTokens = Number(formData.get("max_tokens") ?? config.max_tokens);

    updateConfig.mutate({
      model,
      temperature,
      max_tokens: maxTokens,
      autonomous_mode: config.autonomous_mode,
    });
  };

  return (
    <form
      key={`${config.model}-${config.temperature}-${config.max_tokens}-${config.autonomous_mode}`}
      data-testid="engine-config-form"
      onSubmit={handleSave}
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
            name="model"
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
            name="temperature"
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
            name="max_tokens"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={config.max_tokens}
            min={256}
            max={128000}
            step={256}
          />
        </label>
      </div>
      <div className="flex items-center justify-between gap-3">
        <span className="text-xs" style={{ color: updateConfig.isError ? "var(--status-danger)" : "var(--text-muted)" }}>
          {updateConfig.isError
            ? updateConfig.error.message
            : updateConfig.isSuccess
              ? "저장됨"
              : isFallback
                ? "기본값 표시 중"
                : "현재 설정"}
        </span>
        <button
          type="submit"
          disabled={updateConfig.isPending}
          className="rounded border px-3 py-1.5 text-xs font-medium disabled:opacity-60"
          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)", backgroundColor: "var(--bg-elevated)" }}
        >
          {updateConfig.isPending ? "저장 중" : "저장"}
        </button>
      </div>
    </form>
  );
}

function AutonomousModeToggle() {
  const { data: enabled, isFallback } = useAutonomousMode();
  const updateConfig = useUpdateEngineConfig();
  const isActive = enabled;
  const statusText = updateConfig.isError
    ? updateConfig.error.message
    : updateConfig.isPending
      ? "저장 중"
      : isFallback
        ? "기본값 표시 중"
        : isActive
          ? "활성"
          : "비활성";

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
        <p
          data-testid="autonomous-mode-status"
          className="text-xs"
          style={{ color: updateConfig.isError ? "var(--status-danger)" : "var(--text-muted)" }}
        >
          {statusText}
        </p>
      </div>
      <button
        role="switch"
        aria-label="자율 모드"
        aria-checked={isActive}
        disabled={updateConfig.isPending}
        onClick={() => updateConfig.mutate({ autonomous_mode: !isActive })}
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
  const { data: dashboard, refetch: refetchDashboard } = useEngineDashboard(engineId);
  const eng = ENGINES.find((e) => e.id === engineId);
  const Icon = eng?.icon;
  const status = mapApiStatus(dashboard.status);

  if (engineId === "fde") {
    return <FdeDashboard dashboard={dashboard} statusLabel={status} onRefresh={() => void refetchDashboard()} />;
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
            className="grid items-start gap-4 lg:grid-cols-[minmax(0,7fr)_minmax(0,3fr)]"
          >
            <SponteAutonomousLoopDashboard dashboard={dashboard} />
            <EngineActivityPanel dashboard={dashboard} matchSponteLoopHeight />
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

function EngineActivityPanel({
  dashboard,
  matchSponteLoopHeight = false,
}: {
  dashboard: EngineDashboardResponse;
  matchSponteLoopHeight?: boolean;
}) {
  return (
    <div
      data-testid="engine-activity-panel"
      className={`rounded-lg border p-4 space-y-3 ${matchSponteLoopHeight ? "h-[340px] overflow-hidden" : ""}`}
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="flex items-center gap-2">
        <GitBranch className="h-4 w-4" style={{ color: "var(--brand-primary)" }} />
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          엔진 활동
        </h3>
      </div>
      <div
        data-testid="engine-activity-entries"
        className={matchSponteLoopHeight ? "space-y-2 overflow-y-auto pr-1" : "space-y-2"}
        style={matchSponteLoopHeight ? { maxHeight: "calc(340px - 58px)" } : undefined}
      >
        {dashboard.activity.length === 0 ? (
          <p className="text-xs" style={{ color: "var(--text-muted)" }}>최근 활동이 없습니다.</p>
        ) : dashboard.activity.map((entry, index) => (
          <div
            key={`${entry.timestamp}-${index}`}
            className="border-l pl-3"
            style={{ borderColor: LOG_COLORS[entry.level] ?? "var(--border-default)" }}
          >
            <div className="text-xs font-mono" style={{ color: "var(--text-muted)" }}>
              {formatDateTime(entry.timestamp)}
            </div>
            <div className="text-xs leading-snug" style={{ color: "var(--text-secondary)" }}>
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

type SponteLoopNodeId = "ratio" | "corpus" | "veritas";

const SPONTE_GRAPH_CONFIG = {
  width: 300,
  height: 300,
  nodes: {
    ratio: {
      x: 150,
      y: 51,
      label: "Ratio",
      role: "가치 창출",
      color: "#a855f7",
      glowColor: "rgba(168,85,247,0.6)",
    },
    corpus: {
      x: 51,
      y: 225,
      label: "Corpus",
      role: "실천 자원",
      color: "#3b82f6",
      glowColor: "rgba(59,130,246,0.6)",
    },
    veritas: {
      x: 249,
      y: 225,
      label: "Veritas",
      role: "진실 검증",
      color: "#22c55e",
      glowColor: "rgba(34,197,94,0.6)",
    },
  },
} as const;

const SPONTE_LOOP_EDGES: {
  id: string;
  source: SponteLoopNodeId;
  target: SponteLoopNodeId;
  colorNode: SponteLoopNodeId;
  delays: readonly [number, number];
}[] = [
  { id: "corpus-ratio", source: "corpus", target: "ratio", colorNode: "ratio", delays: [0, 1250] },
  { id: "ratio-corpus", source: "ratio", target: "corpus", colorNode: "corpus", delays: [625, 1875] },
  { id: "ratio-veritas", source: "ratio", target: "veritas", colorNode: "veritas", delays: [0, 1250] },
  { id: "veritas-ratio", source: "veritas", target: "ratio", colorNode: "ratio", delays: [625, 1875] },
  { id: "veritas-corpus", source: "veritas", target: "corpus", colorNode: "corpus", delays: [0, 1250] },
  { id: "corpus-veritas", source: "corpus", target: "veritas", colorNode: "veritas", delays: [625, 1875] },
];

const SPONTE_GRAPH_NODE_SIZE = 78;
const SPONTE_GRAPH_EDGE_RADIUS = 47;

type SponteNodeViewModel = EngineLoopNode & {
  id: SponteLoopNodeId;
  measured: boolean;
  color: string;
  glowColor: string;
  icon: ReactNode;
};

type SponteLoopNodeData = EngineLoopNode & {
  id: SponteLoopNodeId;
  measured: boolean;
};

type SponteLoopData = Omit<EngineAutonomousLoop, "nodes"> & {
  nodes: SponteLoopNodeData[];
  hasCycleData: boolean;
  hasElapsedData: boolean;
};

function SponteAutonomousLoopDashboard({ dashboard }: { dashboard: EngineDashboardResponse }) {
  const loop = buildSponteLoopData(dashboard);
  const isRunning = loop.status === "RUNNING";
  const elapsedSeconds = useLiveElapsedSeconds(loop.started_at, loop.elapsed_seconds, isRunning);
  const ratio = loop.nodes.find((node) => node.id === "ratio") ?? fallbackLoopNode("ratio");
  const corpus = loop.nodes.find((node) => node.id === "corpus") ?? fallbackLoopNode("corpus");
  const veritas = loop.nodes.find((node) => node.id === "veritas") ?? fallbackLoopNode("veritas");
  const statusTone = loopStatusTone(loop.status);

  const nodeStats: SponteNodeViewModel[] = [
    sponteNodeView("ratio", ratio, <Scale className="h-4 w-4" style={{ color: SPONTE_GRAPH_CONFIG.nodes.ratio.color }} />),
    sponteNodeView("corpus", corpus, <Brain className="h-4 w-4" style={{ color: SPONTE_GRAPH_CONFIG.nodes.corpus.color }} />),
    sponteNodeView("veritas", veritas, <ShieldCheck className="h-4 w-4" style={{ color: SPONTE_GRAPH_CONFIG.nodes.veritas.color }} />),
  ];

  return (
    <section
      data-testid="sponte-loop-visualization"
      className={`sponte-loop-shell ${isRunning ? "sponte-loop-running" : ""} overflow-hidden rounded-lg border`}
      style={{ backgroundColor: "#020617", borderColor: "rgba(255,255,255,0.1)" }}
    >
      <style>{`
        @keyframes sponte-node-breathe {
          0%, 100% { opacity: 0.78; }
          50% { opacity: 1; }
        }
        .sponte-node-breathe { animation: sponte-node-breathe 2.4s ease-in-out infinite; }
        @keyframes sponte-dash-flow {
          from { stroke-dashoffset: 18; }
          to { stroke-dashoffset: 0; }
        }
        .sponte-path-flow { animation: sponte-dash-flow 1.5s linear infinite; }
        @media (prefers-reduced-motion: reduce) {
          .sponte-node-breathe, .sponte-path-flow { animation: none !important; }
        }
      `}</style>

      <div
        data-testid="sponte-loop-layout"
        className="grid min-w-0 gap-3 p-3 md:grid-cols-[minmax(0,300px)_minmax(0,1fr)]"
      >
        <div className="relative flex min-h-[316px] min-w-0 items-center justify-center overflow-hidden">
          <SponteLoopNetworkGraph nodes={nodeStats} isRunning={isRunning} />
        </div>

        <SponteLoopStatusPanel
          loop={loop}
          nodes={nodeStats}
          elapsedSeconds={elapsedSeconds}
          statusTone={statusTone}
        />
      </div>
    </section>
  );
}

function sponteNodeView(id: SponteLoopNodeId, node: SponteLoopNodeData, icon: ReactNode): SponteNodeViewModel {
  const config = SPONTE_GRAPH_CONFIG.nodes[id];
  return {
    ...node,
    id,
    label: node.label || config.label,
    role: node.role || config.role,
    color: config.color,
    glowColor: config.glowColor,
    icon,
  };
}

function SponteLoopNetworkGraph({
  nodes,
  isRunning,
}: {
  nodes: SponteNodeViewModel[];
  isRunning: boolean;
}) {
  const svgRef = useRef<SVGSVGElement>(null);

  useEffect(() => {
    if (!svgRef.current) return;

    const svg = d3.select(svgRef.current);
    let disposed = false;
    let particleIndex = 0;
    svg.selectAll("*").interrupt();
    svg.selectAll("*").remove();

    const defs = svg.append("defs");
    const markerId = (id: SponteLoopNodeId) => `sponte-arrow-${id}`;

    const createMarker = (id: SponteLoopNodeId) => {
      const color = SPONTE_GRAPH_CONFIG.nodes[id].color;
      defs.append("marker")
        .attr("id", markerId(id))
        .attr("viewBox", "0 -5 10 10")
        .attr("refX", 8)
        .attr("refY", 0)
        .attr("markerWidth", 6)
        .attr("markerHeight", 6)
        .attr("orient", "auto")
        .append("path")
        .attr("d", "M0,-5L10,0L0,5")
        .attr("fill", color)
        .style("filter", `drop-shadow(0 0 3px ${color})`);
    };

    createMarker("ratio");
    createMarker("corpus");
    createMarker("veritas");

    const drawDirectedPath = (
      id: string,
      sourceId: SponteLoopNodeId,
      targetId: SponteLoopNodeId,
      colorNode: SponteLoopNodeId,
      offset = 12,
    ) => {
      const p1 = SPONTE_GRAPH_CONFIG.nodes[sourceId];
      const p2 = SPONTE_GRAPH_CONFIG.nodes[targetId];
      const dx = p2.x - p1.x;
      const dy = p2.y - p1.y;
      const angle = Math.atan2(dy, dx);
      const perpAngle = angle + Math.PI / 2;
      const startX = p1.x + Math.cos(angle) * SPONTE_GRAPH_EDGE_RADIUS + Math.cos(perpAngle) * offset;
      const startY = p1.y + Math.sin(angle) * SPONTE_GRAPH_EDGE_RADIUS + Math.sin(perpAngle) * offset;
      const endX = p2.x - Math.cos(angle) * SPONTE_GRAPH_EDGE_RADIUS + Math.cos(perpAngle) * offset;
      const endY = p2.y - Math.sin(angle) * SPONTE_GRAPH_EDGE_RADIUS + Math.sin(perpAngle) * offset;
      const color = SPONTE_GRAPH_CONFIG.nodes[colorNode].color;

      return svg.append("path")
        .attr("data-testid", `sponte-flow-edge-${id}`)
        .attr("d", `M${startX},${startY} L${endX},${endY}`)
        .attr("stroke", color)
        .attr("stroke-width", 2)
        .attr("stroke-dasharray", "6,12")
        .attr("fill", "none")
        .attr("class", isRunning ? "sponte-path-flow" : "")
        .attr("marker-end", `url(#${markerId(colorNode)})`)
        .style("filter", `drop-shadow(0 0 4px ${color})`)
        .node();
    };

    const addFlowParticle = (pathNode: SVGPathElement | null, color: string, initialDelay: number) => {
      if (!isRunning || !pathNode) return;
      if (typeof pathNode.getTotalLength !== "function" || typeof pathNode.getPointAtLength !== "function") return;

      const length = pathNode.getTotalLength();
      const particleGroup = svg.append("g")
        .attr("data-testid", `sponte-flow-particle-${particleIndex}`)
        .attr("transform", "translate(-100,-100)");
      particleIndex += 1;

      particleGroup.append("circle")
        .attr("r", 4)
        .attr("fill", "#ffffff")
        .style("filter", `drop-shadow(0 0 5px ${color}) drop-shadow(0 0 10px ${color})`);

      const animate = (delay: number) => {
        if (disposed) return;
        particleGroup
          .transition()
          .delay(delay)
          .duration(2500)
          .ease(d3.easeLinear)
          .attrTween("transform", () => (t) => {
            const point = pathNode.getPointAtLength(t * length);
            return `translate(${point.x},${point.y})`;
          })
          .on("end", () => animate(0));
      };

      animate(initialDelay);
    };

    SPONTE_LOOP_EDGES.forEach((edge) => {
      const pathNode = drawDirectedPath(edge.id, edge.source, edge.target, edge.colorNode);
      const color = SPONTE_GRAPH_CONFIG.nodes[edge.colorNode].color;
      edge.delays.forEach((delay) => addFlowParticle(pathNode, color, delay));
    });

    return () => {
      disposed = true;
      svg.selectAll("*").interrupt();
      svg.selectAll("*").remove();
    };
  }, [isRunning]);

  return (
    <div data-testid="sponte-svg-loop" className="relative mx-auto h-[300px] w-[300px] max-w-full flex-shrink-0">
      <svg
        ref={svgRef}
        data-testid="sponte-loop-svg"
        viewBox={`0 0 ${SPONTE_GRAPH_CONFIG.width} ${SPONTE_GRAPH_CONFIG.height}`}
        className="absolute inset-0 h-full w-full pointer-events-none"
      />

      <div
        data-testid="sponte-center-layer"
        className="absolute left-1/2 top-[54%] flex -translate-x-1/2 -translate-y-1/2 flex-col items-center justify-center text-center pointer-events-none"
      >
        <InfinityIcon className="mb-1.5 h-7 w-7 text-slate-300 opacity-80" />
        <h3 className="text-xs font-bold text-white uppercase">Sponte Loop</h3>
      </div>

      {nodes.map((node) => (
        <SponteGraphNode key={node.id} node={node} isRunning={isRunning} />
      ))}
    </div>
  );
}

function SponteGraphNode({ node, isRunning }: { node: SponteNodeViewModel; isRunning: boolean }) {
  const config = SPONTE_GRAPH_CONFIG.nodes[node.id];
  const totalLabel = node.measured ? formatCount(node.total) : "--";
  const deltaLabel = node.measured ? formatDelta(node.delta) : "--";
  const deltaColor = !node.measured ? "#94a3b8" : node.delta >= 0 ? "#4ade80" : "#f87171";

  return (
    <div
      data-testid={`sponte-node-${node.id}`}
      className={`absolute z-10 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center justify-center rounded-full border-2 bg-[#020617]/80 text-center backdrop-blur-sm transition-transform duration-300 hover:scale-105 ${isRunning ? "sponte-node-breathe" : ""}`}
      style={{
        left: config.x,
        top: config.y,
        width: SPONTE_GRAPH_NODE_SIZE,
        height: SPONTE_GRAPH_NODE_SIZE,
        borderColor: node.color,
        boxShadow: `0 0 20px 2px ${node.glowColor}, inset 0 0 15px 1px ${node.glowColor}`,
      }}
    >
      <div className="mb-0.5">{node.icon}</div>
      <h3 className="text-[10px] font-bold text-white">{node.label}</h3>
      <span className="mt-0.5 text-[8px] text-slate-300">{node.role}</span>
      <div className="mt-0.5 flex items-baseline justify-center gap-1">
        <span className="text-sm font-bold" style={{ color: node.measured ? node.color : "#94a3b8" }}>{totalLabel}</span>
      </div>
      <span className="text-[8px] font-bold leading-none" style={{ color: deltaColor }}>
        {deltaLabel}
      </span>
      <div
        className="absolute inset-[-6px] rounded-full border border-white/10"
        style={{ boxShadow: `0 0 10px 0 ${node.glowColor}` }}
      />
    </div>
  );
}

function SponteLoopStatusPanel({
  loop,
  nodes,
  elapsedSeconds,
  statusTone,
}: {
  loop: EngineAutonomousLoop;
  nodes: SponteNodeViewModel[];
  elapsedSeconds: number;
  statusTone: string;
}) {
  return (
    <div
      data-testid="sponte-loop-status-panel"
      className="flex min-w-0 w-full max-w-[252px] flex-col gap-2 justify-self-center p-2 md:justify-self-end"
    >
      <div
        data-testid="sponte-loop-telemetry-card"
        className="flex min-w-0 flex-col gap-1.5 rounded-md border border-white/10 p-2"
      >
        <div className="mb-0.5 flex items-center justify-between gap-3">
          <h3 className="text-xs font-bold text-white">Sponte Loop</h3>
          <span
            data-testid="sponte-loop-status-badge"
            className="inline-flex items-center gap-1.5 rounded-full border px-1.5 py-0.5 text-[9px] font-semibold"
            style={{
              color: statusTone,
              borderColor: "rgba(255,255,255,0.18)",
            }}
          >
            <span className="h-1.5 w-1.5 rounded-full" style={{ backgroundColor: statusTone, boxShadow: `0 0 8px ${statusTone}` }} />
            {loop.status}
          </span>
        </div>
        <SponteTelemetryRow icon={<Hash className="h-4 w-4" />} label="현재 사이클" value={loop.hasCycleData ? `#${formatCount(loop.current_cycle)}` : "--"} />
        <SponteTelemetryRow icon={<Clock className="h-4 w-4" />} label="시작 시간" value={formatDateTimeFull(loop.started_at)} />
        <SponteTelemetryRow icon={<Hourglass className="h-4 w-4" />} label="경과 시간" value={loop.hasElapsedData ? formatElapsed(elapsedSeconds) : "--"} />
        <SponteTelemetryRow icon={<RefreshCw className="h-4 w-4" />} label="루프 상태" value={loop.status} valueColor={statusTone} last />
      </div>

      <div
        data-testid="sponte-loop-node-stats-card"
        className="flex min-w-0 flex-col gap-1.5 rounded-md border border-white/10 p-2"
      >
        {nodes.map((node) => (
          <div key={node.id} className="flex items-center justify-between gap-3" data-measured={node.measured}>
            <div className="flex min-w-0 items-center gap-2">
              <span className="h-2.5 w-2.5 rounded-full flex-shrink-0" style={{ backgroundColor: node.color, boxShadow: `0 0 10px ${node.glowColor}` }} />
              <span className="truncate text-xs font-medium text-slate-300">{node.label}</span>
            </div>
            <div className="flex items-baseline gap-2">
              <span className="text-sm font-bold text-white">{node.measured ? formatCount(node.total) : "--"}</span>
              <span className="text-xs font-semibold" style={{ color: node.measured ? node.delta >= 0 ? "#4ade80" : "#f87171" : "#94a3b8" }}>
                {node.measured ? formatDelta(node.delta) : "--"}
              </span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function SponteTelemetryRow({
  icon,
  label,
  value,
  valueColor = "#ffffff",
  last = false,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  valueColor?: string;
  last?: boolean;
}) {
  return (
    <div className={`flex items-center justify-between gap-3 py-1 ${last ? "" : "border-b border-white/5"}`}>
      <div className="flex items-center gap-2 text-slate-400">
        <span className="grid h-6 w-6 place-items-center rounded-md border border-white/10">{icon}</span>
        <span className="text-xs font-medium">{label}</span>
      </div>
      <div className="text-right text-xs font-bold text-white" style={{ color: valueColor }}>{value}</div>
    </div>
  );
}

function buildSponteLoopData(dashboard: EngineDashboardResponse): SponteLoopData {
  if (dashboard.autonomous_loop) {
    return {
      ...dashboard.autonomous_loop,
      nodes: normalizeLoopNodes(dashboard.autonomous_loop.nodes),
      hasCycleData: true,
      hasElapsedData: true,
    };
  }

  const ratioTotal = measuredMetricOrAssetNumber(dashboard, "누적 가설", "가설풀");
  const corpusTotal = measuredMetricOrAssetNumber(dashboard, "실험", "실험현황");
  const veritasTotal = measuredMetricOrAssetNumber(dashboard, "판정", "판정결과");
  const status = dashboard.status === "running" ? "RUNNING" : dashboard.status === "offline" ? "OFFLINE" : "STOPPED";

  return {
    current_cycle: Math.max(corpusTotal.value, veritasTotal.value),
    started_at: dashboard.last_activity,
    elapsed_seconds: dashboard.uptime_seconds,
    status,
    nodes: normalizeLoopNodes([
      { id: "ratio", label: "Ratio", role: SPONTE_GRAPH_CONFIG.nodes.ratio.role, total: ratioTotal.value, delta: 0, tone: "purple", measured: ratioTotal.measured },
      { id: "corpus", label: "Corpus", role: SPONTE_GRAPH_CONFIG.nodes.corpus.role, total: corpusTotal.value, delta: 0, tone: "blue", measured: corpusTotal.measured },
      { id: "veritas", label: "Veritas", role: SPONTE_GRAPH_CONFIG.nodes.veritas.role, total: veritasTotal.value, delta: 0, tone: "green", measured: veritasTotal.measured },
    ]),
    hasCycleData: corpusTotal.measured || veritasTotal.measured,
    hasElapsedData: dashboard.last_activity !== null || dashboard.uptime_seconds > 0,
  };
}

function normalizeLoopNodes(nodes: Array<EngineLoopNode & { measured?: boolean }>): SponteLoopNodeData[] {
  const required = ["ratio", "corpus", "veritas"] as const;
  return required.map((id) => {
    const node = nodes.find((item) => item.id === id);
    return node ? { ...node, id, measured: node.measured ?? true } : fallbackLoopNode(id);
  });
}

function fallbackLoopNode(id: "ratio" | "corpus" | "veritas"): SponteLoopNodeData {
  return ({
    ratio: { id: "ratio", label: "Ratio", role: SPONTE_GRAPH_CONFIG.nodes.ratio.role, total: 0, delta: 0, tone: "purple", measured: false },
    corpus: { id: "corpus", label: "Corpus", role: SPONTE_GRAPH_CONFIG.nodes.corpus.role, total: 0, delta: 0, tone: "blue", measured: false },
    veritas: { id: "veritas", label: "Veritas", role: SPONTE_GRAPH_CONFIG.nodes.veritas.role, total: 0, delta: 0, tone: "green", measured: false },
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

function measuredMetricOrAssetNumber(
  dashboard: EngineDashboardResponse,
  metricLabel: string,
  assetLabel: string,
): { value: number; measured: boolean } {
  const metric = dashboard.headline_metrics.find((item) => item.label === metricLabel);
  if (metric) return { value: parseMetricNumber(metric.value), measured: true };
  const asset = dashboard.assets.find((item) => item.label === assetLabel);
  if (asset) return { value: parseMetricNumber(asset.value), measured: true };
  return { value: 0, measured: false };
}

function parseMetricNumber(value: string): number {
  const verdictMatch = value.match(/K(\d+)\/D(\d+)\/C(\d+)/i);
  if (verdictMatch) {
    return verdictMatch.slice(1).reduce((sum, item) => sum + Number(item), 0);
  }
  const numeric = value.replace(/[^\d.-]/g, "");
  return numeric ? Number(numeric) : 0;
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
