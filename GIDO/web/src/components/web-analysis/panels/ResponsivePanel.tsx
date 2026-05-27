import { KpiCard } from "@/components/dashboard/KpiCard";
import { useWebAnalysisResponsive } from "@/hooks/useWebAnalysis";
import { PanelCard, PanelState, StatusBadge } from "./panelShared";

export function ResponsivePanel() {
  const { data, isLoading, isError } = useWebAnalysisResponsive();

  if (isLoading) return <PanelState>반응형 결과를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>반응형 결과를 가져올 수 없습니다.</PanelState>;

  const entries = [
    ["Desktop", data.desktop],
    ["Tablet", data.tablet],
    ["Mobile", data.mobile],
  ] as const;

  return (
    <div className="space-y-4">
      <section className="grid grid-cols-1 md:grid-cols-3 gap-3">
        {entries.map(([label, item]) => (
          <KpiCard key={label} label={label} value={`${item.width}px`} delta={item.status} icon="CheckCircle" />
        ))}
      </section>
      <PanelCard>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>브레이크포인트 검토</h2>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          {entries.map(([label, item]) => (
            <div key={label} className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
              <div className="flex items-center justify-between">
                <strong className="text-sm" style={{ color: "var(--text-primary)" }}>{label}</strong>
                <StatusBadge tone={item.status === "pass" ? "success" : "warning"}>{item.status}</StatusBadge>
              </div>
              <div className="mt-2 text-xs" style={{ color: "var(--text-muted)" }}>기준 너비 {item.width}px</div>
            </div>
          ))}
        </div>
      </PanelCard>
    </div>
  );
}
