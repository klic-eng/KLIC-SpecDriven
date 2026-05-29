import type { ReactNode } from "react";

export function PanelCard({ children, className = "" }: { children: ReactNode; className?: string }) {
  return (
    <div
      className={`rounded-lg border p-4 ${className}`}
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      {children}
    </div>
  );
}

export function PanelState({ children }: { children: ReactNode }) {
  return (
    <PanelCard>
      <div className="py-8 text-center text-sm" style={{ color: "var(--text-muted)" }}>
        {children}
      </div>
    </PanelCard>
  );
}

export function StatusBadge({ children, tone = "neutral" }: { children: ReactNode; tone?: "success" | "warning" | "danger" | "neutral" }) {
  const color = {
    success: "var(--status-success)",
    warning: "var(--status-warning)",
    danger: "var(--status-danger)",
    neutral: "var(--text-muted)",
  }[tone];

  return (
    <span className="rounded-full border px-2 py-0.5 text-xs font-medium" style={{ color, borderColor: color }}>
      {children}
    </span>
  );
}
