import { KpiCard } from "@/components/dashboard/KpiCard";
import { useWebAnalysisStatus } from "@/hooks/useWebAnalysis";
import { PanelCard, PanelState, StatusBadge } from "./panelShared";
import { ScreensPanel } from "./ScreensPanel";

function stepTone(status: string) {
  if (status === "complete") return "success" as const;
  if (status === "running") return "warning" as const;
  return "neutral" as const;
}

export function OverviewPanel() {
  const { data, isLoading, isError } = useWebAnalysisStatus();

  if (isLoading) return <PanelState>웹 분석 상태를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>웹 분석 상태를 가져올 수 없습니다.</PanelState>;

  const completed = data.steps.filter((step) => step.status === "complete").length;
  const running = data.steps.filter((step) => step.status === "running").length;

  return (
    <div className="space-y-4">
      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="선택 스펙" value={data.selected_spec} icon="FileText" />
        <KpiCard label="버전" value={data.version} icon="BadgeCheck" />
        <KpiCard label="현재 단계" value={data.stage} icon="Activity" />
        <KpiCard label="완료 단계" value={`${completed}/${data.steps.length}`} delta={running ? "진행 중" : "대기 없음"} icon="ListChecks" />
      </section>
      <PanelCard>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>분석 플로우</h2>
        <div className="grid grid-cols-1 md:grid-cols-3 xl:grid-cols-6 gap-3">
          {data.steps.map((step, index) => (
            <div key={step.id} className="rounded border p-3" data-status={step.status} style={{ borderColor: "var(--border-default)" }}>
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>{index + 1}. {step.label}</span>
                <StatusBadge tone={stepTone(step.status)}>{step.status}</StatusBadge>
              </div>
            </div>
          ))}
        </div>
      </PanelCard>
      <ScreensPanel />
    </div>
  );
}
