import { Card } from "@/components/ui/card";
import { ICON_MAP } from "@/lib/icon-registry";

interface KpiCardProps {
  label: string;
  value: string;
  delta?: string;
  icon?: string;
  sparkline?: number[];
  trendArrow?: 'up' | 'down' | 'flat';
}

export function KpiCard({ label, value, delta, icon, sparkline, trendArrow }: KpiCardProps) {
  const isPositive = delta && delta.startsWith("+");
  const isNegative = delta && delta.startsWith("-");
  const Icon = icon ? ICON_MAP[icon] : undefined;

  return (
    <Card
      data-testid="kpi-card"
      className="p-4 flex flex-col gap-2"
      style={{
        backgroundColor: "var(--kpi-card-bg)",
        borderColor: "var(--kpi-card-border)",
      }}
    >
      <div className="flex items-center justify-between">
        <span
          className="text-xs font-medium"
          style={{ color: "var(--kpi-card-label-fg)" }}
        >
          {label}
        </span>
        {Icon && (
          <span data-testid="kpi-icon" style={{ color: "var(--kpi-card-label-fg)" }}>
            <Icon className="w-4 h-4" />
          </span>
        )}
      </div>
      <span
        className="text-2xl font-bold"
        style={{ color: "var(--kpi-card-value-fg)" }}
      >
        {value}
      </span>
      {delta && (
        <span
          data-delta={isPositive ? "positive" : isNegative ? "negative" : "neutral"}
          className="text-xs font-medium"
          style={{
            color: isPositive
              ? "var(--kpi-card-delta-up-fg)"
              : isNegative
                ? "var(--kpi-card-delta-down-fg)"
                : "var(--kpi-card-label-fg)",
          }}
        >
          {delta}
        </span>
      )}
      {sparkline && (
        <svg
          data-testid="kpi-sparkline"
          viewBox="0 0 100 30"
          className="w-full h-6"
          preserveAspectRatio="none"
        >
          <polyline
            points={sparkline
              .map((v, i) => {
                const x = (i / (sparkline.length - 1)) * 100;
                const max = Math.max(...sparkline);
                const min = Math.min(...sparkline);
                const range = max - min || 1;
                const y = 30 - ((v - min) / range) * 28;
                return `${x},${y}`;
              })
              .join(' ')}
            fill="none"
            stroke="var(--brand-primary)"
            strokeWidth="2"
          />
        </svg>
      )}
      {trendArrow === 'up' && (
        <span data-testid="trend-arrow-up" style={{ color: 'var(--kpi-card-delta-up-fg)' }}>↑</span>
      )}
      {trendArrow === 'down' && (
        <span data-testid="trend-arrow-down" style={{ color: 'var(--kpi-card-delta-down-fg)' }}>↓</span>
      )}
      {trendArrow === 'flat' && (
        <span data-testid="trend-arrow-flat" style={{ color: 'var(--text-muted)' }}>→</span>
      )}
    </Card>
  );
}
