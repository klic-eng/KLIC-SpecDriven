import { useWebAnalysisUsability } from "@/hooks/useWebAnalysis";
import { formatDecimal } from "@/lib/number-format";
import { PanelCard, PanelState } from "./panelShared";

const LABELS: Record<string, string> = {
  visibility: "가시성",
  consistency: "일관성",
  control: "사용자 제어",
  error_prevention: "오류 방지",
  cognitive_load: "인지 부하",
  flexibility: "유연성",
  aesthetics: "심미성",
  help: "도움말",
};

export function UsabilityPanel() {
  const { data, isLoading, isError } = useWebAnalysisUsability();

  if (isLoading) return <PanelState>사용성 점수를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>사용성 점수를 가져올 수 없습니다.</PanelState>;

  const entries = Object.entries(data.scores);
  const average = entries.length ? entries.reduce((sum, [, value]) => sum + value, 0) / entries.length : 0;

  return (
    <div className="space-y-4">
      <PanelCard>
        <div className="flex items-end justify-between gap-3">
          <div>
            <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>사용성 평가</h2>
            <p className="text-xs mt-1" style={{ color: "var(--text-muted)" }}>휴리스틱 기준별 점수</p>
          </div>
          <strong className="text-3xl" style={{ color: "var(--text-primary)" }}>{formatDecimal(average)}<span className="text-sm">/100</span></strong>
        </div>
      </PanelCard>
      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        {entries.map(([key, value]) => (
          <PanelCard key={key}>
            <div className="text-xs" style={{ color: "var(--text-muted)" }}>{LABELS[key] ?? key}</div>
            <div className="mt-2 text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>{formatDecimal(value)}<span className="text-xs">/100</span></div>
            <div className="mt-3 h-1.5 rounded" style={{ backgroundColor: "var(--bg-inset)" }}>
              <div className="h-full rounded" style={{ width: `${value}%`, backgroundColor: value >= 80 ? "var(--status-success)" : "var(--status-warning)" }} />
            </div>
          </PanelCard>
        ))}
      </section>
    </div>
  );
}
