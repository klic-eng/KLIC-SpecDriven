import { CircularProgress } from "@/components/charts/CircularProgress";
import { DataTable, type Column } from "@/components/data-table/DataTable";
import { useWebAnalysisDesignSystem } from "@/hooks/useWebAnalysis";
import { formatPercent } from "@/lib/number-format";
import type { WebAnalysisDesignCheck } from "@/types/web-analysis";
import { PanelCard, PanelState, StatusBadge } from "./panelShared";

const columns: Column<WebAnalysisDesignCheck>[] = [
  { key: "name", label: "검사 항목", sortable: true },
  { key: "score", label: "점수", sortable: true, render: (value) => formatPercent(Number(value)) },
  { key: "status", label: "상태", render: (value) => <StatusBadge tone={String(value).includes("pass") ? "success" : "warning"}>{String(value)}</StatusBadge> },
];

export function DesignSystemPanel() {
  const { data, isLoading, isError } = useWebAnalysisDesignSystem();

  if (isLoading) return <PanelState>디자인 시스템 결과를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>디자인 시스템 결과를 가져올 수 없습니다.</PanelState>;

  return (
    <div className="grid grid-cols-1 xl:grid-cols-4 gap-4">
      <PanelCard>
        <CircularProgress value={data.consistency_score} label="일관성 점수" size={150} />
      </PanelCard>
      <PanelCard className="xl:col-span-3">
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>디자인 토큰/컴포넌트 검사</h2>
        <DataTable columns={columns} data={data.checks} pageSize={8} emptyMessage="검사 항목이 없습니다." />
      </PanelCard>
    </div>
  );
}
