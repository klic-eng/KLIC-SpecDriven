import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { LineChart } from "@/components/charts/LineChart";
import { DonutChart } from "@/components/charts/DonutChart";
import { CircularProgress } from "@/components/charts/CircularProgress";
import { DataTable } from "@/components/data-table/DataTable";
import { RightSidebar } from "@/components/layout/RightSidebar";
import { computeKpiValues } from "@/hooks/useKpiData";
import type { Column } from "@/components/data-table/DataTable";

const DEFAULT_KPI_INPUT = {
  totalRequirements: 0,
  coveredRequirements: 0,
  totalTests: 0,
  passedTests: 0,
  complianceRate: 0,
  qualityGatePassed: true,
  activeExperiments: 0,
  securityIssues: 0,
  buildsTotal: 0,
  buildsPassed: 0,
  requirementsDrift: 0,
};

const PERFORMANCE_DATA = [
  { week: "W1", coverage: 62, tests: 45, quality: 71 },
  { week: "W2", coverage: 68, tests: 52, quality: 74 },
  { week: "W3", coverage: 71, tests: 58, quality: 78 },
  { week: "W4", coverage: 75, tests: 61, quality: 82 },
  { week: "W5", coverage: 79, tests: 65, quality: 85 },
  { week: "W6", coverage: 84, tests: 70, quality: 88 },
];

const STATUS_DATA = [
  { name: "Active", value: 12, color: "var(--status-success)" },
  { name: "Review", value: 5, color: "var(--status-warning)" },
  { name: "Draft", value: 8, color: "var(--status-info)" },
  { name: "Closed", value: 3, color: "var(--text-muted)" },
];

const PRIORITY_DATA = [
  { name: "MVP", value: 6, color: "var(--gido-green)" },
  { name: "Core", value: 9, color: "var(--gido-blue)" },
  { name: "Product", value: 7, color: "var(--gido-yellow)" },
  { name: "RFP", value: 2, color: "var(--gido-red)" },
];

const CATEGORY_DATA = [
  { name: "IT", value: 5, color: "var(--brand-primary)" },
  { name: "Public", value: 3, color: "var(--brand-accent)" },
  { name: "Finance", value: 2, color: "var(--gido-purple)" },
  { name: "Medical", value: 1, color: "var(--gido-orange)" },
];

interface RecentSpec extends Record<string, unknown> {
  id: string;
  name: string;
  status: string;
  coverage: number;
  updated: string;
}

const RECENT_COLUMNS: Column<RecentSpec>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "Name", sortable: true },
  { key: "status", label: "Status" },
  { key: "coverage", label: "Coverage", sortable: true },
  { key: "updated", label: "Updated", sortable: true },
];

const RECENT_DATA: RecentSpec[] = [
  { id: "S-001", name: "User Auth", status: "active", coverage: 92, updated: "2h ago" },
  { id: "S-002", name: "Data Pipeline", status: "review", coverage: 78, updated: "4h ago" },
  { id: "S-003", name: "API Gateway", status: "draft", coverage: 45, updated: "1d ago" },
  { id: "S-004", name: "Payment", status: "active", coverage: 88, updated: "6h ago" },
  { id: "S-005", name: "Notification", status: "closed", coverage: 100, updated: "3d ago" },
];

const SIDEBAR_SECTIONS = [
  {
    title: "Recent Activity",
    content: (
      <ul className="space-y-2 text-xs">
        <li>spec validate — user-auth — 2m ago</li>
        <li>test passed — 42 tests — 5m ago</li>
        <li>quality check — PASS — 12m ago</li>
      </ul>
    ),
  },
  {
    title: "Quick Stats",
    content: (
      <dl className="space-y-1 text-xs">
        <div className="flex justify-between"><dt>Specs</dt><dd>24</dd></div>
        <div className="flex justify-between"><dt>Tests</dt><dd>1,084</dd></div>
        <div className="flex justify-between"><dt>Projects</dt><dd>8</dd></div>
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
          Run Quality Check
        </button>
      </div>
    ),
  },
];

const KPI_SPARKLINES: Record<string, number[]> = {
  "spec-coverage": [55, 60, 62, 68, 75, 79, 84],
  "tdd-pass-rate": [70, 75, 80, 82, 88, 90, 94],
  "compliance-score": [90, 92, 91, 95, 97, 98, 100],
  "quality-gate": [1, 1, 0, 1, 1, 1, 1],
  "active-experiments": [3, 5, 4, 6, 5, 7, 6],
  "security-issues": [5, 4, 3, 3, 2, 1, 0],
  "build-stability": [85, 88, 90, 92, 95, 97, 99],
  "req-drift": [8, 6, 5, 4, 3, 2, 1],
};

export default function Overview() {
  const kpiValues = computeKpiValues(DEFAULT_KPI_INPUT);

  return (
    <div data-testid="view-root" data-view="overview" className="flex h-full">
      {/* Main content */}
      <main className="flex-1 p-6 space-y-6 overflow-y-auto">
        <h1
          className="text-2xl font-semibold"
          style={{ color: "var(--text-primary)" }}
        >
          Operations Center
        </h1>

        <WorkflowStrip />

        {/* KPI 8종 — 4-col grid with sparklines */}
        <section aria-label="Key Performance Indicators">
          <h2
            className="text-sm font-semibold mb-3"
            style={{ color: "var(--text-muted)" }}
          >
            Key Metrics
          </h2>
          <div
            data-testid="kpi-grid"
            className="grid grid-cols-2 md:grid-cols-4 gap-4"
          >
            {kpiValues.map((kpi) => (
              <KpiCard
                key={kpi.id}
                label={kpi.label}
                value={kpi.value}
                delta={kpi.delta}
                icon={kpi.icon}
                sparkline={KPI_SPARKLINES[kpi.id]}
              />
            ))}
          </div>
        </section>

        {/* Charts row: Line + Donuts + CircularProgress */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="md:col-span-2">
            <LineChart
              data={PERFORMANCE_DATA}
              xAxisKey="week"
              lines={[
                { dataKey: "coverage", color: "var(--brand-primary)", name: "Coverage" },
                { dataKey: "tests", color: "var(--status-success)", name: "Tests" },
                { dataKey: "quality", color: "var(--brand-accent)", name: "Quality" },
              ]}
              height={250}
              title="Performance Over Time"
            />
          </div>
          <div className="flex flex-col items-center justify-center gap-4">
            <CircularProgress value={87} label="Overall Health" size={140} />
          </div>
        </div>

        {/* 3 Donut charts */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <DonutChart data={STATUS_DATA} title="By Status" />
          <DonutChart data={PRIORITY_DATA} title="By Priority" />
          <DonutChart data={CATEGORY_DATA} title="By Category" />
        </div>

        {/* Data table */}
        <section aria-label="Recent Specs">
          <DataTable columns={RECENT_COLUMNS} data={RECENT_DATA} searchable pageSize={5} />
        </section>
      </main>

      {/* Right sidebar */}
      <RightSidebar sections={SIDEBAR_SECTIONS} />
    </div>
  );
}
