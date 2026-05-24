import { useParams } from "react-router-dom";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { getActiveStage } from "@/hooks/useWorkflow";
import { ICON_MAP } from "@/lib/icon-registry";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { LineChart } from "@/components/charts/LineChart";
import { BarChart } from "@/components/charts/BarChart";
import { DonutChart } from "@/components/charts/DonutChart";
import { DataTable } from "@/components/data-table/DataTable";
import { RightSidebar } from "@/components/layout/RightSidebar";
import { useWorkflowMetrics } from "@/hooks/useWorkflowMetrics";
import { useWorkflowPipeline } from "@/hooks/useWorkflowPipeline";
import { useWorkflowItems } from "@/hooks/useWorkflowItems";
import { useWorkflowTasks } from "@/hooks/useWorkflowTasks";
import { useQualityTrends } from "@/api/quality";
import type { Column } from "@/components/data-table/DataTable";

// Fallback performance data when trends API is unavailable
const PERFORMANCE_DATA_FALLBACK = [
  { week: "W1", specs: 12, tests: 85, quality: 82 },
  { week: "W2", specs: 18, tests: 102, quality: 85 },
  { week: "W3", specs: 22, tests: 130, quality: 88 },
  { week: "W4", specs: 25, tests: 145, quality: 90 },
  { week: "W5", specs: 28, tests: 160, quality: 92 },
  { week: "W6", specs: 35, tests: 185, quality: 94 },
];

interface WorkflowRow extends Record<string, unknown> {
  id: string;
  name: string;
  stage: string;
  status: string;
  progress: number;
  assignee: string;
}

const WORKFLOW_COLUMNS: Column<WorkflowRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "이름", sortable: true },
  { key: "stage", label: "단계", sortable: true },
  { key: "status", label: "상태" },
  { key: "assignee", label: "담당자" },
];

export default function Workflow() {
  const { stage } = useParams<{ stage?: string }>();
  const { data: metrics } = useWorkflowMetrics();
  const { data: pipeline } = useWorkflowPipeline();
  const { data: tasksData } = useWorkflowTasks();
  const { data: itemsData } = useWorkflowItems();

  const stageDistribution = [
    { name: "완료", value: pipeline.stages.filter((s) => s.id === "code-ship").reduce((a, s) => a + s.spec_count, 0), color: "var(--status-success)" },
    { name: "진행 중", value: pipeline.stages.filter((s) => ["spec-new", "spec-validate", "code-create", "code-review"].includes(s.id)).reduce((a, s) => a + s.spec_count, 0), color: "var(--brand-primary)" },
    { name: "차단", value: 0, color: "var(--status-danger)" },
    { name: "대기", value: pipeline.stages.filter((s) => s.id === "brainstorm").reduce((a, s) => a + s.spec_count, 0), color: "var(--status-warning)" },
  ];

  const recentActivity = itemsData.items.slice(0, 6).map((item) => ({
    stage: item.stage,
    name: item.name,
    label: `${item.stage} — ${item.name} — ${item.duration_hours}h`,
  }));

  const sidebarSections = [
    {
      title: "최근 활동",
      content: (
        <ul className="space-y-2 text-xs">
          {recentActivity.length > 0 ? (
            recentActivity.map((activity) => (
              <li key={`${activity.stage}-${activity.name}`}>{activity.label}</li>
            ))
          ) : (
            <li>활동 내역 없음</li>
          )}
        </ul>
      ),
    },
    {
      title: "빠른 통계",
      content: (
        <dl className="space-y-1 text-xs">
          <div className="flex justify-between"><dt>활성</dt><dd>{metrics.active_tasks}</dd></div>
          <div className="flex justify-between"><dt>전체</dt><dd>{metrics.total_workflows}</dd></div>
          <div className="flex justify-between"><dt>완료율</dt><dd>{metrics.completion_rate}%</dd></div>
          <div className="flex justify-between"><dt>태스크</dt><dd>{tasksData.tasks.length}건</dd></div>
        </dl>
      ),
    },
    {
      title: "작업",
      content: (
        <div className="space-y-2">
          <button
            className="w-full text-xs px-3 py-1.5 rounded border"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            새 스펙
          </button>
          <button
            className="w-full text-xs px-3 py-1.5 rounded border"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            파이프라인 실행
          </button>
        </div>
      ),
    },
  ];

  return (
    <div data-testid="view-root" data-view="workflow" className="flex h-full">
      <main className="flex-1 p-6 space-y-6 overflow-y-auto">
        <h1
          className="text-2xl font-semibold"
          style={{ color: "var(--text-primary)" }}
        >
          워크플로우
        </h1>

        <WorkflowStrip activeStageId={stage} />

        {stage ? (
          <StagePanel stageId={stage} />
        ) : (
          <WorkflowDashboard stageDistribution={stageDistribution} />
        )}
      </main>

      <RightSidebar sections={sidebarSections} />
    </div>
  );
}

function StagePanel({ stageId }: { stageId: string }) {
  const stageDef = getActiveStage(stageId);
  const Icon = stageDef ? ICON_MAP[stageDef.icon] : undefined;

  return (
    <section
      data-testid="stage-content-panel"
      data-stage={stageId}
      className="rounded-lg border p-6 space-y-4"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <div className="flex items-center gap-3">
        {Icon && (
          <span style={{ color: "var(--brand-primary)" }}>
            <Icon className="w-6 h-6" />
          </span>
        )}
        <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
          {stageDef?.label ?? stageId}
        </h2>
      </div>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        <code className="font-mono">{stageId}</code> 단계 작업 공간
      </p>
    </section>
  );
}

function WorkflowDashboard({ stageDistribution }: { stageDistribution: { name: string; value: number; color: string }[] }) {
  const { data: metrics } = useWorkflowMetrics();
  const { data: pipeline } = useWorkflowPipeline();
  const { data: itemsData } = useWorkflowItems();
  const { data: trendsData } = useQualityTrends();
  const blocked = itemsData.items.filter((item) => item.status === "blocked").length;
  const waiting = pipeline.stages
    .filter((stage) => stage.spec_count === 0)
    .length;
  const reworkRate = Math.max(0, Math.round(100 - metrics.completion_rate));

  const kpis = [
    { label: "전체 진행 중", value: String(metrics.active_tasks), delta: `+${metrics.active_tasks}`, icon: "FileText" },
    { label: "전체 완료", value: String(Math.max(metrics.total_workflows - metrics.active_tasks, 0)), delta: "", icon: "CheckCircle" },
    { label: "평균 리드타임", value: `${metrics.avg_duration_hours}h`, delta: "", icon: "Clock" },
    { label: "성공률", value: `${metrics.completion_rate}%`, delta: "", icon: "ShieldCheck" },
    { label: "차단된 항목", value: String(blocked), delta: blocked > 0 ? `-${blocked}` : "0", icon: "AlertTriangle" },
    { label: "대기 중", value: String(waiting), delta: "", icon: "Timer" },
    { label: "재작업 비율", value: `${reworkRate}%`, delta: "", icon: "RefreshCw" },
  ];

  const categoryData = pipeline.stages.map((s) => ({
    stage: s.name,
    count: s.spec_count,
  }));

  const tableRows: WorkflowRow[] = itemsData.items.map((item) => ({
    id: item.id,
    name: item.name,
    stage: item.stage,
    status: item.status,
    progress: item.status === "implemented" ? 100 : item.status === "approved" ? 75 : 40,
    assignee: item.assignee || "—",
  }));

  // Build line chart data from trends API snapshots
  const performanceData = (() => {
    if (!trendsData || trendsData.length === 0) return PERFORMANCE_DATA_FALLBACK;
    const allSnapshots = trendsData
      .flatMap((t) => t.snapshots)
      .sort((a, b) => a.timestamp - b.timestamp);
    if (allSnapshots.length === 0) return PERFORMANCE_DATA_FALLBACK;
    return allSnapshots.map((snap, i) => ({
      week: snap.date.slice(5) || `W${i + 1}`,
      specs: Math.round(snap.t_map * 10),
      tests: Math.round(snap.t_cov * 10),
      quality: Math.round(snap.trust_score),
    }));
  })();

  return (
    <div className="space-y-6">
      {/* KPI 7종 */}
      <section aria-label="Workflow Metrics">
        <div className="grid grid-cols-2 md:grid-cols-4 xl:grid-cols-7 gap-4">
          {kpis.map((kpi) => (
            <KpiCard
              key={kpi.label}
              label={kpi.label}
              value={kpi.value}
              delta={kpi.delta}
              icon={kpi.icon}
            />
          ))}
        </div>
      </section>

      {/* Charts row: Line + Bar + Donut */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="md:col-span-2 space-y-4">
          <LineChart
            data={performanceData}
            xAxisKey="week"
            lines={[
              { dataKey: "specs", color: "var(--brand-primary)", name: "스펙" },
              { dataKey: "tests", color: "var(--status-success)", name: "테스트" },
              { dataKey: "quality", color: "var(--brand-accent)", name: "품질" },
            ]}
            height={250}
            title="성능 추이"
          />
          <BarChart
            data={categoryData}
            xAxisKey="stage"
            bars={[
              { dataKey: "count", color: "var(--brand-primary)", name: "항목" },
            ]}
            height={200}
            title="카테고리 비교"
          />
        </div>
        <DonutChart
          data={stageDistribution}
          title="단계 분포"
          height={300}
        />
      </div>

      {/* Data table */}
      <section aria-label="Workflow Items">
        <DataTable
          columns={WORKFLOW_COLUMNS}
          data={tableRows}
          searchable
          pageSize={5}
        />
      </section>
    </div>
  );
}
