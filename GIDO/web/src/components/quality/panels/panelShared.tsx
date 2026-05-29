import { Link } from "react-router-dom";
import { KpiCard } from "@/components/dashboard/KpiCard";

export function PanelSection({
  testId,
  title,
  description,
  children,
}: {
  testId: string;
  title: string;
  description?: string;
  children: React.ReactNode;
}) {
  return (
    <section data-testid={testId} className="mt-4 space-y-4">
      <div>
        <h2 className="text-lg font-semibold" style={{ color: "var(--text-primary)" }}>{title}</h2>
        {description && <p className="mt-1 text-sm" style={{ color: "var(--text-muted)" }}>{description}</p>}
      </div>
      {children}
    </section>
  );
}

export function KpiGrid({ items }: { items: { label: string; value: string; icon: string }[] }) {
  return (
    <div className="grid grid-cols-2 md:grid-cols-3 xl:grid-cols-6 gap-3">
      {items.map((item) => (
        <KpiCard key={item.label} label={item.label} value={item.value} icon={item.icon} />
      ))}
    </div>
  );
}

export function EmptyState({ children, linkTo }: { children: React.ReactNode; linkTo?: string }) {
  return (
    <div className="rounded-lg border p-6 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}>
      {children}
      {linkTo && (
        <>
          {" "}
          <Link to={linkTo} className="font-medium" style={{ color: "var(--brand-primary)" }}>스펙 목록 →</Link>
        </>
      )}
    </div>
  );
}

export function StatusBadge({ label, tone }: { label: string; tone: string }) {
  return (
    <span className="rounded px-2 py-0.5 text-[11px] font-semibold" style={{ color: tone, backgroundColor: "var(--bg-inset)" }}>
      {label}
    </span>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function scoreTone(score: number) {
  if (score >= 80) return "var(--status-success)";
  if (score >= 60) return "var(--status-warning)";
  return "var(--status-danger)";
}
