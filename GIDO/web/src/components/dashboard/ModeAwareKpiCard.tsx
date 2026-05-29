import { useGidoMode } from "@/hooks/useGidoMode";
import { KpiCard } from "./KpiCard";

/**
 * ModeAwareKpiCard — 모드별 표현 분기 KPI 카드
 *
 * fulfills: G-UIR-MODE-003
 * Operator: 집계 표현 (KpiCard 그대로)
 * Developer: 집계 + "상세 보기" 링크 표시
 */

interface ModeAwareKpiCardProps {
  label: string;
  value: string;
  delta?: string;
  icon?: string;
}

export function ModeAwareKpiCard({ label, value, delta, icon }: ModeAwareKpiCardProps) {
  const { mode, isDeveloper } = useGidoMode();

  return (
    <div data-testid="mode-aware-kpi" data-mode={mode} className="relative">
      <KpiCard label={label} value={value} delta={delta} icon={icon} />
      {isDeveloper && (
        <span
          className="absolute top-2 right-2 text-[10px] font-medium px-1.5 py-0.5 rounded"
          style={{
            color: "var(--text-muted)",
            backgroundColor: "var(--bg-elevated)",
          }}
        >
          Detail
        </span>
      )}
    </div>
  );
}
