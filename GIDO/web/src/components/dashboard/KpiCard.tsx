import { Card } from "@/components/ui/card";
import { Shield } from "lucide-react";

/**
 * KpiCard — Overview KPI 카드
 *
 * fulfills: G-UIR-OV-001, G-STR-COMP-003
 * --kpi-card-* 토큰 (4-component.css) 사용.
 */

const ICON_MAP: Record<string, React.ComponentType<{ className?: string }>> = {
  Shield,
};

interface KpiCardProps {
  label: string;
  value: string;
  delta?: string;
  icon?: string;
}

export function KpiCard({ label, value, delta, icon }: KpiCardProps) {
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
    </Card>
  );
}
