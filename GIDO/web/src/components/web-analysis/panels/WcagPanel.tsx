import { KpiCard } from "@/components/dashboard/KpiCard";
import { useWebAnalysisWcag } from "@/hooks/useWebAnalysis";
import { formatPercent } from "@/lib/number-format";
import { PanelCard, PanelState } from "./panelShared";

export function WcagPanel() {
  const { data, isLoading, isError } = useWebAnalysisWcag();

  if (isLoading) return <PanelState>WCAG 결과를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>WCAG 결과를 가져올 수 없습니다.</PanelState>;

  const passRate = data.total > 0 ? (data.passed / data.total) * 100 : 0;

  return (
    <div className="space-y-4">
      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="전체 항목" value={`${data.total}`} icon="ListChecks" />
        <KpiCard label="준수" value={`${data.passed}`} delta={formatPercent(passRate)} icon="CheckCircle" />
        <KpiCard label="부분 준수" value={`${data.partial}`} icon="ShieldAlert" />
        <KpiCard label="미준수" value={`${data.failed}`} icon="AlertTriangle" />
      </section>
      <PanelCard>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>준수 수준 분포</h2>
        <div className="space-y-3">
          {Object.entries(data.levels).map(([level, summary]) => {
            const total = summary.passed + summary.partial + summary.failed || 1;
            return (
              <div key={level} className="space-y-1">
                <div className="flex justify-between text-xs" style={{ color: "var(--text-secondary)" }}>
                  <span>{level}</span>
                  <span>{summary.passed} / {total}</span>
                </div>
                <div className="flex h-2 overflow-hidden rounded" style={{ backgroundColor: "var(--bg-inset)" }}>
                  <div style={{ width: `${(summary.passed / total) * 100}%`, backgroundColor: "var(--status-success)" }} />
                  <div style={{ width: `${(summary.partial / total) * 100}%`, backgroundColor: "var(--status-warning)" }} />
                  <div style={{ width: `${(summary.failed / total) * 100}%`, backgroundColor: "var(--status-danger)" }} />
                </div>
              </div>
            );
          })}
        </div>
      </PanelCard>
    </div>
  );
}
