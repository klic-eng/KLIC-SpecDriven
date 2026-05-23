import { useState } from "react";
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

const ENGINES = [
  { id: "sponte", label: "Sponte", icon: Zap, description: "Autonomous experiment loop engine" },
  { id: "muse", label: "MUSE", icon: Brain, description: "Self-improvement pattern engine" },
  { id: "copula", label: "Copula", icon: Link2, description: "Multi-agent collaboration framework" },
  { id: "fde", label: "FDE", icon: Palette, description: "Frontend design engine" },
] as const;

type EngineStatus = "ACTIVE" | "IDLE" | "LIMIT" | "OFFLINE";

const DEFAULT_STATUSES: Record<string, EngineStatus> = {
  sponte: "IDLE",
  muse: "ACTIVE",
  copula: "IDLE",
  fde: "IDLE",
};

function statusColor(status: EngineStatus): string {
  switch (status) {
    case "ACTIVE": return "var(--status-success)";
    case "IDLE": return "var(--text-muted)";
    case "LIMIT": return "var(--status-warning)";
    case "OFFLINE": return "var(--status-danger)";
  }
}

const AGENT_METRICS = [
  { label: "Tokens", value: "1.2M", delta: "+340K", icon: "Hash" },
  { label: "Tasks", value: "847", delta: "+62", icon: "ListTodo" },
  { label: "Inferences", value: "3,291", delta: "+218", icon: "Cpu" },
  { label: "Latency", value: "142ms", delta: "-18ms", icon: "Timer" },
];

const KG_NODES: Node[] = [
  { id: "orchestrator", data: { label: "Orchestrator" }, position: { x: 250, y: 0 } },
  { id: "sponte", data: { label: "Sponte" }, position: { x: 0, y: 120 } },
  { id: "muse", data: { label: "MUSE" }, position: { x: 170, y: 120 } },
  { id: "copula", data: { label: "Copula" }, position: { x: 340, y: 120 } },
  { id: "fde", data: { label: "FDE" }, position: { x: 510, y: 120 } },
  { id: "llm", data: { label: "LLM" }, position: { x: 100, y: 260 } },
  { id: "repo", data: { label: "Repo" }, position: { x: 300, y: 260 } },
  { id: "spec", data: { label: "Specs" }, position: { x: 480, y: 260 } },
];

const KG_EDGES: Edge[] = [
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

const LOG_ENTRIES = [
  { id: 1, timestamp: "14:32:01", level: "info", message: "Sponte experiment #47 started" },
  { id: 2, timestamp: "14:31:55", level: "info", message: "MUSE pattern extraction completed" },
  { id: 3, timestamp: "14:30:22", level: "warn", message: "Copula agent timeout — retrying" },
  { id: 4, timestamp: "14:29:18", level: "info", message: "FDE prototype generated: dashboard-v3" },
  { id: 5, timestamp: "14:28:05", level: "error", message: "LLM rate limit hit — backing off" },
  { id: 6, timestamp: "14:27:30", level: "info", message: "Orchestrator dispatch completed" },
];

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
          AI Engines
        </h1>
        <EngineDetailPanel engineId={engine} />
      </div>
    );
  }

  return (
    <div data-testid="view-root" data-view="engines" className="p-6 space-y-6">
      <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
        AI Engines
      </h1>

      {/* Engine cards */}
      <section aria-label="Engines">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          {ENGINES.map((eng) => {
            const status = DEFAULT_STATUSES[eng.id];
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

      {/* Agent metrics */}
      <section aria-label="Agent Metrics">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          {AGENT_METRICS.map((m) => (
            <KpiCard key={m.label} label={m.label} value={m.value} delta={m.delta} icon={m.icon} />
          ))}
        </div>
      </section>

      {/* Knowledge Graph + Circular Progress */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <section aria-label="Knowledge Graph" className="md:col-span-2">
          <div
            data-testid="knowledge-graph"
            className="rounded-lg border"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <h3 className="text-sm font-semibold p-3 pb-0" style={{ color: "var(--text-primary)" }}>
              Knowledge Graph
            </h3>
            <div style={{ height: 300 }}>
              <ReactFlow nodes={KG_NODES} edges={KG_EDGES} fitView>
                <Background />
                <Controls />
              </ReactFlow>
            </div>
          </div>
        </section>

        <section aria-label="Resource Usage" className="flex flex-col gap-4">
          <CircularProgress value={72} label="Memory" subtitle="5.8 / 8 GB" />
          <CircularProgress value={58} label="CPU" subtitle="4.6 / 8 cores" />
          <CircularProgress value={34} label="Network" subtitle="340 Mbps" />
        </section>
      </div>

      {/* Config + Execution Log */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div className="space-y-4">
          <EngineConfigForm />
          <AutonomousModeToggle />
        </div>
        <ExecutionLog />
      </div>
    </div>
  );
}

function EngineConfigForm() {
  return (
    <div
      data-testid="engine-config-form"
      className="rounded-lg border p-4 space-y-3"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
        Engine Configuration
      </h3>
      <div className="space-y-2">
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          Model
          <select
            aria-label="Model"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue="claude-sonnet-4-6"
          >
            <option value="claude-opus-4-7">Claude Opus 4.7</option>
            <option value="claude-sonnet-4-6">Claude Sonnet 4.6</option>
            <option value="claude-haiku-4-5">Claude Haiku 4.5</option>
          </select>
        </label>
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          Temperature
          <input
            type="number"
            aria-label="Temperature"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={0.7}
            min={0}
            max={2}
            step={0.1}
          />
        </label>
        <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
          Max Tokens
          <input
            type="number"
            aria-label="Max tokens"
            className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            defaultValue={4096}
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
  const [enabled, setEnabled] = useState(false);
  return (
    <div
      data-testid="autonomous-mode-toggle"
      className="rounded-lg border p-4 flex items-center justify-between"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div>
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          Autonomous Mode
        </h3>
        <p className="text-xs" style={{ color: "var(--text-muted)" }}>
          Enable self-directed experiment cycles
        </p>
      </div>
      <button
        role="switch"
        aria-checked={enabled}
        onClick={() => setEnabled(!enabled)}
        className="relative w-10 h-5 rounded-full transition-colors"
        style={{ backgroundColor: enabled ? "var(--status-success)" : "var(--bg-inset)" }}
      >
        <span
          className="absolute top-0.5 w-4 h-4 rounded-full bg-white transition-transform"
          style={{ left: enabled ? "22px" : "2px" }}
        />
      </button>
    </div>
  );
}

function ExecutionLog() {
  return (
    <div
      data-testid="execution-log"
      className="rounded-lg border p-4 space-y-2"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
        Execution Log
      </h3>
      <div className="space-y-1 max-h-64 overflow-y-auto">
        {LOG_ENTRIES.map((entry) => (
          <div
            key={entry.id}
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
  const eng = ENGINES.find((e) => e.id === engineId);
  const status = DEFAULT_STATUSES[engineId] ?? "OFFLINE";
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
            color: statusColor(status as EngineStatus),
            backgroundColor: `color-mix(in srgb, ${statusColor(status as EngineStatus)} 15%, transparent)`,
          }}
        >
          {status}
        </span>
      </div>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        {eng?.description ?? "Unknown engine"} — detail panel content area.
      </p>
    </section>
  );
}
