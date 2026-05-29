import { DataTable, type Column } from "@/components/data-table/DataTable";
import { useWebAnalysisIssues } from "@/hooks/useWebAnalysis";
import type { WebAnalysisIssue } from "@/types/web-analysis";
import { PanelCard, PanelState, StatusBadge } from "./panelShared";

const severityOrder: Record<string, number> = { critical: 0, warning: 1, info: 2 };

const columns: Column<WebAnalysisIssue>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "severity", label: "심각도", render: (value) => <StatusBadge tone={value === "critical" ? "danger" : value === "warning" ? "warning" : "neutral"}>{String(value)}</StatusBadge> },
  { key: "title", label: "이슈", sortable: true },
  { key: "count", label: "건수", sortable: true },
];

export function IssuesPanel() {
  const { data, isLoading, isError } = useWebAnalysisIssues();

  if (isLoading) return <PanelState>접근성 이슈를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>접근성 이슈를 가져올 수 없습니다.</PanelState>;

  const issues = [...data.issues].sort((a, b) => (severityOrder[a.severity] ?? 9) - (severityOrder[b.severity] ?? 9));

  return (
    <PanelCard>
      <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>접근성 이슈</h2>
      <DataTable columns={columns} data={issues} pageSize={8} searchable emptyMessage="발견된 접근성 이슈가 없습니다." />
    </PanelCard>
  );
}
