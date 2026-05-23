import { useParams, Link } from "react-router-dom";
import { Card } from "@/components/ui/card";
import {
  Zap,
  Brain,
  Link2,
  Palette,
} from "lucide-react";

/**
 * AI Engines — 4개 엔진 통합 뷰
 *
 * fulfills: G-SFR-IA-002 (Muse/Copula/FDE 흡수), G-UIR-OV-002 (엔진 상태)
 * /engines       → 4개 엔진 카드 그리드
 * /engines/:engine → 엔진 상세 패널
 */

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

export default function AiEngines() {
  const { engine } = useParams<{ engine?: string }>();

  return (
    <div data-testid="view-root" data-view="engines" className="p-6 space-y-6">
      <h1
        className="text-2xl font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        AI Engines
      </h1>

      {engine ? (
        <EngineDetailPanel engineId={engine} />
      ) : (
        <EnginesOverview />
      )}
    </div>
  );
}

function EnginesOverview() {
  return (
    <div data-testid="engines-overview" className="grid grid-cols-2 gap-4">
      {ENGINES.map((eng) => {
        const status = DEFAULT_STATUSES[eng.id];
        const Icon = eng.icon;
        return (
          <Link
            key={eng.id}
            to={`/engines/${eng.id}`}
            className="no-underline"
          >
            <Card
              data-testid={`engine-card-${eng.id}`}
              className="p-5 space-y-3 hover:border-[var(--brand-primary)] transition-colors cursor-pointer"
              style={{
                backgroundColor: "var(--card-bg)",
                borderColor: "var(--card-border)",
              }}
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <Icon className="w-5 h-5" style={{ color: "var(--brand-primary)" }} />
                  <span
                    className="text-base font-semibold"
                    style={{ color: "var(--text-primary)" }}
                  >
                    {eng.label}
                  </span>
                </div>
                <span
                  data-testid={`engine-status-${eng.id}`}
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
                {eng.description}
              </p>
            </Card>
          </Link>
        );
      })}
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
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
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
