import { useMemo } from "react";
import { HeatmapGrid } from "@/components/charts/HeatmapGrid";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { useGap } from "@/hooks/useGap";
import { formatPercent } from "@/lib/number-format";

interface MissingRow {
  spec: string;
  req: string;
}

export function GapAnalysisPanel() {
  const { data: gapResponse, isLoading, isError } = useGap();

  const heatmapData = useMemo(() => {
    if (!gapResponse?.specs?.length) return [];
    return gapResponse.specs.flatMap((spec) => [
      { row: spec.id, col: "Match Rate", value: spec.match_rate / 100 },
      { row: spec.id, col: "Implemented", value: spec.total > 0 ? spec.implemented / spec.total : 0 },
      { row: spec.id, col: "Missing", value: spec.total > 0 ? (spec.total - spec.implemented) / spec.total : 0 },
    ]);
  }, [gapResponse]);

  const missingRows: MissingRow[] = useMemo(() => {
    if (!gapResponse?.specs) return [];
    return gapResponse.specs.flatMap((spec) =>
      spec.missing_requirements.map((req) => ({ spec: spec.id, req })),
    );
  }, [gapResponse]);

  if (isLoading) {
    return <div className="mt-4 p-6 text-sm" style={{ color: "var(--text-muted)" }}>로딩 중...</div>;
  }

  if (isError || !gapResponse) {
    return <GapEmptyState tone="muted">갭 분석 데이터를 가져올 수 없습니다</GapEmptyState>;
  }

  if (gapResponse.overall_rate >= 100) {
    return <GapEmptyState tone="success">모든 요구사항이 커버되었습니다 ✓</GapEmptyState>;
  }

  const totalGap = gapResponse.specs.reduce((sum, spec) => sum + Math.max(spec.total - spec.implemented, 0), 0);

  return (
    <section data-testid="gap-analysis-panel" className="mt-4 space-y-4">
      <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
        <KpiCard label="전체 갭" value={String(totalGap)} icon="AlertTriangle" />
        <KpiCard label="커버리지율" value={formatPercent(gapResponse.overall_rate)} icon="BarChart3" />
        <KpiCard label="미구현 수" value={String(missingRows.length)} icon="FileText" />
      </div>

      {heatmapData.length > 0 && <HeatmapGrid data={heatmapData} title="갭 분석 히트맵" />}

      <div className="overflow-hidden rounded-lg border" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}>
              <th className="px-4 py-2 font-medium" style={{ color: "var(--text-muted)" }}>스펙</th>
              <th className="px-4 py-2 font-medium" style={{ color: "var(--text-muted)" }}>미커버 요구사항</th>
            </tr>
          </thead>
          <tbody>
            {missingRows.map((row, index) => (
              <tr key={`${row.spec}-${row.req}-${index}`} className="border-b" style={{ borderColor: "var(--border-default)" }}>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: "var(--text-primary)" }}>{row.spec}</td>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: "var(--text-muted)" }}>{row.req}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function GapEmptyState({ children, tone }: { children: React.ReactNode; tone: "muted" | "success" }) {
  return (
    <section
      className="mt-4 rounded-lg border p-8 text-center"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <p className="text-sm" style={{ color: tone === "success" ? "var(--status-success)" : "var(--text-muted)" }}>{children}</p>
    </section>
  );
}
