import { DataTable, type Column } from "@/components/data-table/DataTable";
import { useWebAnalysisScreens } from "@/hooks/useWebAnalysis";
import { formatPercent } from "@/lib/number-format";
import type { WebAnalysisScreen } from "@/types/web-analysis";
import { PanelCard, PanelState, StatusBadge } from "./panelShared";

const columns: Column<WebAnalysisScreen>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "화면명", sortable: true },
  { key: "type", label: "유형", sortable: true },
  { key: "priority", label: "우선순위" },
  { key: "wcag_score", label: "WCAG 점수", sortable: true, render: (value) => formatPercent(Number(value)) },
  { key: "status", label: "상태", render: (value) => <StatusBadge tone={String(value).includes("fail") ? "danger" : "success"}>{String(value)}</StatusBadge> },
];

export function ScreensPanel() {
  const { data, isLoading, isError } = useWebAnalysisScreens();

  if (isLoading) return <PanelState>화면 목록을 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>화면 목록을 가져올 수 없습니다.</PanelState>;

  return (
    <PanelCard>
      <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>화면 목록</h2>
      <DataTable columns={columns} data={data.screens} pageSize={8} searchable emptyMessage="분석된 화면이 없습니다." />
    </PanelCard>
  );
}
