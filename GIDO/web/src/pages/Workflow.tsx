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
import type { Column } from "@/components/data-table/DataTable";

const WORKFLOW_KPIS = [
  { label: "Specs Processed", value: "142", delta: "+18", icon: "FileText", sparkline: [80, 95, 102, 110, 125, 142] },
  { label: "Tests Generated", value: "1,084", delta: "+156", icon: "FlaskConical", sparkline: [600, 720, 810, 900, 980, 1084] },
  { label: "Quality Score", value: "94%", delta: "+3.2%", icon: "CheckCircle", sparkline: [85, 88, 90, 91, 93, 94] },
  { label: "Avg Cycle Time", value: "2.4h", delta: "-0.3h", icon: "Hammer", sparkline: [3.5, 3.2, 3.0, 2.8, 2.6, 2.4] },
];

const PERFORMANCE_DATA = [
  { week: "W1", specs: 12, tests: 85, quality: 82 },
  { week: "W2", specs: 18, tests: 102, quality: 85 },
  { week: "W3", specs: 22, tests: 130, quality: 88 },
  { week: "W4", specs: 25, tests: 145, quality: 90 },
  { week: "W5", specs: 28, tests: 160, quality: 92 },
  { week: "W6", specs: 35, tests: 185, quality: 94 },
];

const CATEGORY_DATA = [
  { stage: "Brainstorm", count: 18 },
  { stage: "Spec New", count: 25 },
  { stage: "Validate", count: 22 },
  { stage: "Code", count: 30 },
  { stage: "Review", count: 15 },
  { stage: "Ship", count: 12 },
];

const STAGE_DISTRIBUTION = [
  { name: "Complete", value: 45, color: "var(--status-success)" },
  { name: "In Progress", value: 28, color: "var(--brand-primary)" },
  { name: "Blocked", value: 7, color: "var(--status-danger)" },
  { name: "Pending", value: 15, color: "var(--status-warning)" },
];

interface WorkflowItem extends Record<string, unknown> {
  id: string;
  name: string;
  stage: string;
  status: string;
  progress: number;
  assignee: string;
}

const WORKFLOW_COLUMNS: Column<WorkflowItem>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "Name", sortable: true },
  { key: "stage", label: "Stage", sortable: true },
  { key: "status", label: "Status" },
  { key: "progress", label: "Progress", sortable: true },
  { key: "assignee", label: "Assignee" },
];

const WORKFLOW_DATA: WorkflowItem[] = [
  { id: "W-001", name: "User Auth Spec", stage: "validate", status: "active", progress: 85, assignee: "Team A" },
  { id: "W-002", name: "Data Pipeline", stage: "code-create", status: "in-progress", progress: 60, assignee: "Team B" },
  { id: "W-003", name: "API Gateway", stage: "brainstorm", status: "pending", progress: 20, assignee: "Team C" },
  { id: "W-004", name: "Payment Module", stage: "quality-check", status: "active", progress: 92, assignee: "Team A" },
  { id: "W-006", name: "Notification", stage: "code-ship", status: "complete", progress: 100, assignee: "Team D" },
  { id: "W-007", name: "Dashboard", stage: "spec-new", status: "blocked", progress: 35, assignee: "Team B" },
];

const SIDEBAR_SECTIONS = [
  {
    title: "Recent Activity",
    content: (
      <ul className="space-y-2 text-xs">
        <li>validate — user-auth — 2m ago</li>
        <li>code-create — data-pipeline — 8m ago</li>
        <li>quality-check — payment — 15m ago</li>
        <li>brainstorm — api-gw — 30m ago</li>
      </ul>
    ),
  },
  {
    title: "Quick Stats",
    content: (
      <dl className="space-y-1 text-xs">
        <div className="flex justify-between"><dt>Active</dt><dd>8</dd></div>
        <div className="flex justify-between"><dt>Blocked</dt><dd>2</dd></div>
        <div className="flex justify-between"><dt>Avg Progress</dt><dd>68%</dd></div>
      </dl>
    ),
  },
  {
    title: "Actions",
    content: (
      <div className="space-y-2">
        <button
          className="w-full text-xs px-3 py-1.5 rounded border"
          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
        >
          New Spec
        </button>
        <button
          className="w-full text-xs px-3 py-1.5 rounded border"
          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
        >
          Run Pipeline
        </button>
      </div>
    ),
  },
];

export default function Workflow() {
  const { stage } = useParams<{ stage?: string }>();

  return (
    <div data-testid="view-root" data-view="workflow" className="flex h-full">
      <main className="flex-1 p-6 space-y-6 overflow-y-auto">
        <h1
          className="text-2xl font-semibold"
          style={{ color: "var(--text-primary)" }}
        >
          Workflow
        </h1>

        <WorkflowStrip activeStageId={stage} />

        {stage ? (
          <StagePanel stageId={stage} />
        ) : (
          <WorkflowDashboard />
        )}
      </main>

      <RightSidebar sections={SIDEBAR_SECTIONS} />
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
        Stage workspace for <code className="font-mono">{stageId}</code> — content area.
      </p>
    </section>
  );
}

function WorkflowDashboard() {
  return (
    <div className="space-y-6">
      {/* KPI 4종 */}
      <section aria-label="Workflow Metrics">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          {WORKFLOW_KPIS.map((kpi) => (
            <KpiCard
              key={kpi.label}
              label={kpi.label}
              value={kpi.value}
              delta={kpi.delta}
              icon={kpi.icon}
              sparkline={kpi.sparkline}
            />
          ))}
        </div>
      </section>

      {/* Charts row: Line + Bar + Donut */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="md:col-span-2 space-y-4">
          <LineChart
            data={PERFORMANCE_DATA}
            xAxisKey="week"
            lines={[
              { dataKey: "specs", color: "var(--brand-primary)", name: "Specs" },
              { dataKey: "tests", color: "var(--status-success)", name: "Tests" },
              { dataKey: "quality", color: "var(--brand-accent)", name: "Quality" },
            ]}
            height={250}
            title="Performance Over Time"
          />
          <BarChart
            data={CATEGORY_DATA}
            xAxisKey="stage"
            bars={[
              { dataKey: "count", color: "var(--brand-primary)", name: "Items" },
            ]}
            height={200}
            title="Category Comparison"
          />
        </div>
        <DonutChart
          data={STAGE_DISTRIBUTION}
          title="Stage Distribution"
          height={300}
        />
      </div>

      {/* Data table */}
      <section aria-label="Workflow Items">
        <DataTable
          columns={WORKFLOW_COLUMNS}
          data={WORKFLOW_DATA}
          searchable
          pageSize={5}
        />
      </section>
    </div>
  );
}
