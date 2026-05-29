import { Link } from "react-router-dom";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { formatDecimal } from "@/lib/number-format";
import type { SpecSummary } from "@/types/spec";
import type React from "react";

export function PanelShell({
  testId,
  title,
  description,
  children,
}: {
  testId: string;
  title: string;
  description: string;
  children: React.ReactNode;
}) {
  return (
    <section
      data-testid={testId}
      className="rounded-lg border p-6 space-y-4"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div>
        <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>{title}</h2>
        <p className="mt-1 text-sm" style={{ color: "var(--text-muted)" }}>{description}</p>
      </div>
      {children}
    </section>
  );
}

export function KpiGrid({ items }: { items: { label: string; value: string; icon: string; delta?: string }[] }) {
  return (
    <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
      {items.map((item) => (
        <KpiCard key={item.label} label={item.label} value={item.value} delta={item.delta ?? ""} icon={item.icon} />
      ))}
    </div>
  );
}

export function EmptyState({ message }: { message: string }) {
  return (
    <div className="rounded-lg border p-6 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}>
      {message} <Link to="/specs" className="font-medium" style={{ color: "var(--brand-primary)" }}>스펙 목록</Link>
    </div>
  );
}

export function QualityBar({ value }: { value: number }) {
  const pct = Math.max(0, Math.min(100, value));
  const color = pct >= 80 ? "var(--status-success)" : pct >= 60 ? "var(--status-warning)" : "var(--status-danger)";
  return (
    <div className="min-w-[8rem]">
      <div className="flex items-center justify-between text-xs">
        <span style={{ color: "var(--text-muted)" }}>TRUST5</span>
        <span style={{ color }}>{formatDecimal(pct)}</span>
      </div>
      <div className="mt-1 h-2 overflow-hidden rounded-full" style={{ backgroundColor: "var(--bg-inset)" }}>
        <div className="h-full rounded-full" style={{ width: `${pct}%`, backgroundColor: color }} />
      </div>
    </div>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function specComplexity(specs: SpecSummary[]): string {
  if (specs.length === 0) return "0";
  const total = specs.reduce((sum, spec) => sum + spec.requirements.total, 0);
  return (total / specs.length).toFixed(1);
}

// eslint-disable-next-line react-refresh/only-export-components
export function avgQuality(specs: SpecSummary[]): string {
  if (specs.length === 0) return formatDecimal(0);
  return formatDecimal(specs.reduce((sum, spec) => sum + spec.quality_score, 0) / specs.length);
}

// eslint-disable-next-line react-refresh/only-export-components
export function priorityLabel(priority: string): string {
  return ({ critical: "긴급", high: "높음", medium: "중간", low: "낮음" } as Record<string, string>)[priority] ?? priority;
}
