import { Zap, Brain, Link2, Palette } from "lucide-react";

/**
 * EngineStatusWidget — Overview AI 엔진 상태 위젯
 *
 * fulfills: G-UIR-OV-002 (Sponte/MUSE/Copula/FDE 상태 표시)
 */

const ENGINES = [
  { id: "sponte", label: "Sponte", icon: Zap, status: "IDLE" as const },
  { id: "muse", label: "MUSE", icon: Brain, status: "ACTIVE" as const },
  { id: "copula", label: "Copula", icon: Link2, status: "IDLE" as const },
  { id: "fde", label: "FDE", icon: Palette, status: "IDLE" as const },
] as const;

type Status = "ACTIVE" | "IDLE" | "LIMIT" | "OFFLINE";

function statusColor(s: Status): string {
  switch (s) {
    case "ACTIVE": return "var(--status-success)";
    case "IDLE": return "var(--text-muted)";
    case "LIMIT": return "var(--status-warning)";
    case "OFFLINE": return "var(--status-danger)";
  }
}

export function EngineStatusWidget() {
  return (
    <section
      aria-label="AI Engine Status"
      data-testid="engine-status-widget"
      className="rounded-lg border p-4 space-y-3"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <h3
        className="text-sm font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        AI Engines
      </h3>
      <div className="space-y-2">
        {ENGINES.map((eng) => {
          const Icon = eng.icon;
          const color = statusColor(eng.status);
          return (
            <div
              key={eng.id}
              data-testid={`engine-indicator-${eng.id}`}
              className="flex items-center justify-between"
            >
              <div className="flex items-center gap-2">
                <Icon className="w-4 h-4" style={{ color: "var(--text-muted)" }} />
                <span className="text-sm" style={{ color: "var(--text-secondary)" }}>
                  {eng.label}
                </span>
              </div>
              <span
                className="flex items-center gap-1.5 text-xs font-medium"
                style={{ color }}
              >
                <span
                  className="w-1.5 h-1.5 rounded-full"
                  style={{ backgroundColor: color }}
                />
                {eng.status}
              </span>
            </div>
          );
        })}
      </div>
    </section>
  );
}
