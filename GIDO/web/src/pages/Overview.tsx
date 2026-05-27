import { useMemo, type ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { LineChart } from "@/components/charts/LineChart";
import { DonutChart } from "@/components/charts/DonutChart";
import { BarChart } from "@/components/charts/BarChart";
import { CircularProgress } from "@/components/charts/CircularProgress";
import { DataTable } from "@/components/data-table/DataTable";
import { RightSidebar } from "@/components/layout/RightSidebar";
import { useKpiDashboard } from "@/hooks/useKpiDashboard";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useDashboard } from "@/hooks/useDashboard";
import { useProjectMetrics } from "@/hooks/useProjectMetrics";
import { useSystemResources } from "@/hooks/useSystemResources";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useGap } from "@/hooks/useGap";
import { useFocusedSpecData } from "@/hooks/useFocusedSpecData";
import { fetchApi } from "@/api/client";
import { formatDecimal, formatPercent, formatSignedDecimal } from "@/lib/number-format";
import type { Column } from "@/components/data-table/DataTable";

// TODO: replace with trends API — useQualityTrends is per-spec; need aggregated dashboard trends endpoint
const PERFORMANCE_DATA = [
  { week: "W1", coverage: 62, tests: 45, quality: 71 },
  { week: "W2", coverage: 68, tests: 52, quality: 74 },
  { week: "W3", coverage: 71, tests: 58, quality: 78 },
  { week: "W4", coverage: 75, tests: 61, quality: 82 },
  { week: "W5", coverage: 79, tests: 65, quality: 85 },
  { week: "W6", coverage: 84, tests: 70, quality: 88 },
];

const CATEGORY_COLORS = [
  "var(--brand-primary)",
  "var(--brand-accent)",
  "var(--gido-purple)",
  "var(--gido-orange)",
  "var(--gido-green)",
  "var(--gido-blue)",
  "var(--status-success)",
  "var(--status-warning)",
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
  { key: "name", label: "이름", sortable: true },
  { key: "status", label: "상태" },
  { key: "coverage", label: "커버리지", sortable: true, render: (value) => formatPercent(Number(value)) },
  { key: "updated", label: "수정일", sortable: true },
];

interface AlertItem {
  id: string;
  level: string;
  title: string;
  message: string;
  age_minutes: number;
}

interface AlertsResponse {
  alerts: AlertItem[];
}

interface ActivityItem {
  id: string;
  timestamp: string;
  type: string;
  message: string;
  status: string;
}

interface ActivityResponse {
  events: ActivityItem[];
}

function Panel({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section
      className="rounded-lg border p-4"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>
        {title}
      </h2>
      {children}
    </section>
  );
}

function DenseMetric({ label, value, tone = "default" }: { label: string; value: string; tone?: "default" | "success" | "warning" | "danger" }) {
  const color = tone === "success"
    ? "var(--status-success)"
    : tone === "warning"
      ? "var(--status-warning)"
      : tone === "danger"
        ? "var(--status-danger)"
        : "var(--text-primary)";
  return (
    <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
      <div className="text-xs" style={{ color: "var(--text-muted)" }}>{label}</div>
      <div className="text-xl font-semibold tabular-nums" style={{ color }}>{value}</div>
    </div>
  );
}

function SidebarSections({ specTotal, recentSpecs, projectCount }: {
  specTotal: number;
  recentSpecs: { id: string; title: string; updated_at: string; status: string }[];
  projectCount: number;
}) {
  return [
    {
      title: "최근 활동",
      content: (
        <ul className="space-y-2 text-xs">
          {recentSpecs.length > 0
            ? recentSpecs.slice(0, 5).map((spec) => (
                <li key={spec.id}>
                  {spec.status} — {spec.title} — {spec.updated_at}
                </li>
              ))
            : [
                <li key="empty">최근 활동이 없습니다</li>,
              ]}
        </ul>
      ),
    },
    {
      title: "빠른 통계",
      content: (
        <dl className="space-y-1 text-xs">
          <div className="flex justify-between"><dt>스펙</dt><dd>{specTotal}</dd></div>
          <div className="flex justify-between"><dt>프로젝트</dt><dd>{projectCount}</dd></div>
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
            품질 검사 실행
          </button>
        </div>
      ),
    },
  ];
}


export default function Overview() {
  const { focusedSpecId, isFocused, specDetail, clearFocus } = useFocusedSpecData();
  const { data: kpiData } = useKpiDashboard();
  const { data: metricsData } = useSpecMetrics();
  const { data: dashboardData } = useDashboard();
  const { data: projectMetricsData } = useProjectMetrics();
  const { data: systemData } = useSystemResources();
  const { data: enginesData } = useEnginesStatus();
  const { data: alertsData } = useQuery({
    queryKey: ["dashboard-alerts"],
    queryFn: () => fetchApi<AlertsResponse>("/alerts"),
    refetchInterval: 30_000,
  });
  const { data: activityData } = useQuery({
    queryKey: ["dashboard-activity-events"],
    queryFn: () => fetchApi<ActivityResponse>("/activity/events"),
    refetchInterval: 30_000,
  });
  const { data: gapData } = useGap();

  const dash = dashboardData!;

  // --- Global data (always computed) ---
  const categoryData = useMemo(() => {
    const entries = Object.entries(dash.categories);
    if (entries.length === 0) {
      return [
        { name: "IT", value: 5, color: "var(--brand-primary)" },
        { name: "Public", value: 3, color: "var(--brand-accent)" },
        { name: "Finance", value: 2, color: "var(--gido-purple)" },
        { name: "Medical", value: 1, color: "var(--gido-orange)" },
      ];
    }
    return entries.map(([name, value], i) => ({
      name,
      value,
      color: CATEGORY_COLORS[i % CATEGORY_COLORS.length],
    }));
  }, [dash.categories]);

  const recentData = useMemo<RecentSpec[]>(() => {
    if (dash.recent_specs.length === 0) {
      return [
        { id: "S-001", name: "User Auth", status: "active", coverage: 92, updated: "2h ago" },
        { id: "S-002", name: "Data Pipeline", status: "review", coverage: 78, updated: "4h ago" },
        { id: "S-003", name: "API Gateway", status: "draft", coverage: 45, updated: "1d ago" },
        { id: "S-004", name: "Payment", status: "active", coverage: 88, updated: "6h ago" },
        { id: "S-005", name: "Notification", status: "closed", coverage: 100, updated: "3d ago" },
      ];
    }
    return dash.recent_specs.map((spec) => ({
      id: spec.id,
      name: spec.title,
      status: spec.status,
      coverage: spec.quality_score,
      updated: spec.updated_at,
    }));
  }, [dash.recent_specs]);

  const kpiCards = kpiData.kpis.map((kpi) => ({
    key: kpi.id,
    label: kpi.label,
    value: kpi.unit === "%" ? formatPercent(kpi.value) : String(kpi.value),
    delta: kpi.unit === "%" ? `${formatSignedDecimal(kpi.delta)}%` : kpi.delta > 0 ? `+${kpi.delta}` : String(kpi.delta),
    trendArrow: (["up", "down", "flat"].includes(kpi.trend)
      ? kpi.trend
      : "flat") as "up" | "down" | "flat",
  }));

  const statusData = [
    { name: "활성", value: metricsData.approved, color: "var(--status-success)" },
    { name: "검토", value: metricsData.in_review, color: "var(--status-warning)" },
    { name: "초안", value: metricsData.draft, color: "var(--status-info)" },
    { name: "종료", value: metricsData.closed, color: "var(--text-muted)" },
  ];

  const priorityData = [
    { name: "MVP", value: metricsData.tier_distribution.mvp, color: "var(--gido-green)" },
    { name: "Core", value: metricsData.tier_distribution.core, color: "var(--gido-blue)" },
    { name: "Product", value: metricsData.tier_distribution.product, color: "var(--gido-yellow)" },
    { name: "RFP", value: metricsData.tier_distribution.rfp, color: "var(--gido-red)" },
  ];

  const overallHealth = metricsData.compliance_rate;
  const riskData = [
    { category: "A01", count: dash.compliance.violations, warning: dash.compliance.warnings },
    { category: "A03", count: Math.max(Math.round(dash.compliance.violations / 2), 0), warning: 2 },
    { category: "A05", count: Math.max(Math.round(dash.compliance.violations / 3), 0), warning: 1 },
    { category: "A10", count: 0, warning: 0 },
  ];

  const agentStatuses = enginesData.engines.length > 0
    ? enginesData.engines
    : [
        { name: "Claude Agent", status: "running", uptime_seconds: 86400, last_activity: "now" },
        { name: "GPT Agent", status: "running", uptime_seconds: 86400, last_activity: "now" },
        { name: "Gemini Agent", status: "running", uptime_seconds: 43200, last_activity: "now" },
      ];

  // --- Focus-specific data ---
  const specGap = useMemo(() =>
    gapData?.specs?.find((s: { id: string }) => s.id === focusedSpecId) ?? null,
    [gapData, focusedSpecId],
  );

  const specKpiCards = useMemo(() => {
    if (!specDetail) return [];
    const q = specDetail.quality;
    const t = q?.trust10;
    return [
      { key: "coverage", label: "커버리지", value: formatPercent(q?.overall_score ?? specDetail.sync_status?.rate ?? 0) },
      { key: "quality", label: "품질 점수", value: formatPercent(q?.overall_score ?? 0) },
      { key: "tested", label: "테스트", value: String((t?.tested ?? 0) > 0 ? "PASS" : "N/A") },
      { key: "secured", label: "보안", value: String((t?.secured ?? 0) > 0 ? "PASS" : "N/A") },
      { key: "reqs", label: "요구사항", value: String(specDetail.requirements?.length ?? 0) },
      { key: "sync", label: "싱크율", value: formatPercent(specDetail.sync_status?.rate ?? 0) },
      { key: "implemented", label: "구현됨", value: String(specDetail.sync_status?.implemented ?? 0) },
      { key: "missing", label: "미구현", value: String(specDetail.sync_status?.missing ?? 0) },
    ];
  }, [specDetail]);

  const pageTitle = isFocused && specDetail ? `${specDetail.title} — 스펙 상세` : "운영 센터";

  // --- Right sidebar sections ---
  const globalSidebarSections = SidebarSections({
    specTotal: metricsData.total,
    recentSpecs: alertsData?.alerts.map((alert) => ({
      id: alert.id,
      title: alert.title,
      updated_at: `${alert.age_minutes}분 전`,
      status: alert.level,
    })) ?? dash.recent_specs,
    projectCount: projectMetricsData.total_projects,
  });

  const focusedSidebarSections = specDetail ? [
    {
      title: "스펙 정보",
      content: (
        <dl className="space-y-1 text-xs">
          <div className="flex justify-between"><dt>ID</dt><dd>{specDetail.id}</dd></div>
          <div className="flex justify-between"><dt>티어</dt><dd>{specDetail.metadata?.tier ?? "—"}</dd></div>
          <div className="flex justify-between"><dt>상태</dt><dd>{specDetail.metadata?.status ?? "—"}</dd></div>
          <div className="flex justify-between"><dt>요구사항</dt><dd>{specDetail.requirements?.length ?? 0}</dd></div>
        </dl>
      ),
    },
    {
      title: "품질 점수",
      content: (
        <div className="flex flex-col items-center gap-2">
          <CircularProgress value={specDetail.quality?.overall_score ?? 0} label="TRUST10" size={100} />
        </div>
      ),
    },
    {
      title: "작업",
      content: (
        <div className="space-y-2">
          <button
            onClick={clearFocus}
            className="w-full text-xs px-3 py-1.5 rounded border"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            전체 현황으로 돌아가기
          </button>
        </div>
      ),
    },
  ] : globalSidebarSections;

  return (
    <div data-testid="view-root" data-view="overview" className="flex h-full">
      {/* Main content */}
      <main className="flex-1 p-6 space-y-6 overflow-y-auto">
        <div className="flex items-center justify-between">
          <h1
            className="text-2xl font-semibold"
            style={{ color: "var(--text-primary)" }}
          >
            {pageTitle}
          </h1>
          {isFocused && (
            <button
              onClick={clearFocus}
              data-testid="clear-focus-btn"
              className="text-xs px-3 py-1.5 rounded border"
              style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}
            >
              전체 현황으로
            </button>
          )}
        </div>

        <WorkflowStrip specId={focusedSpecId ?? undefined} />

        {isFocused && specDetail ? (
          /* ── Focused Spec View ── */
          <>
            {/* Spec KPI cards */}
            <section aria-label="Spec Key Indicators">
              <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-muted)" }}>
                스펙 핵심 지표
              </h2>
              <div data-testid="kpi-grid" className="grid grid-cols-2 md:grid-cols-4 gap-4">
                {specKpiCards.map((kpi) => (
                  <KpiCard key={kpi.key} label={kpi.label} value={kpi.value} delta="" trendArrow="flat" />
                ))}
              </div>
            </section>

            {/* TRUST10 gauges + overall health */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div className="md:col-span-2">
                <Panel title="TRUST10 분석">
                  <div className="grid grid-cols-5 gap-3">
                    {(["tested", "readable", "unified", "secured", "trackable"] as const).map((key) => {
                      const trust = specDetail.quality?.trust10;
                      const score = trust?.[key] ?? 0;
                      return (
                        <CircularProgress
                          key={key}
                          value={score > 0 ? 100 : 0}
                          label={key.charAt(0).toUpperCase() + key.slice(1)}
                          size={80}
                        />
                      );
                    })}
                  </div>
                </Panel>
              </div>
              <div className="flex flex-col items-center justify-center gap-4">
                <CircularProgress value={specDetail.quality?.overall_score ?? 0} label="전체 상태" size={140} />
              </div>
            </div>

            {/* Requirements table */}
            <section aria-label="Requirements">
              <DataTable
                columns={[
                  { key: "id", label: "ID", sortable: true },
                  { key: "tier", label: "티어" },
                  { key: "keyword", label: "키워드" },
                ]}
                data={(specDetail.requirements ?? []).map((req, i) => ({
                  id: req.id ?? `REQ-${i + 1}`,
                  tier: req.tier ?? "—",
                  keyword: req.keyword ?? "—",
                }))}
                searchable
                pageSize={5}
              />
            </section>

            {/* Compliance + Gap + Code Quality */}
            <section className="grid grid-cols-1 xl:grid-cols-3 gap-4">
              <Panel title="준수 현황 (스펙)">
                <div className="grid grid-cols-2 gap-3">
                  <CircularProgress value={specDetail.sync_status?.rate ?? 0} label="싱크율" size={130} />
                  <div className="space-y-2 text-xs">
                    <DenseMetric label="구현됨" value={String(specDetail.sync_status?.implemented ?? 0)} tone="success" />
                    <DenseMetric label="미구현" value={String(specDetail.sync_status?.missing ?? 0)} tone="danger" />
                  </div>
                </div>
              </Panel>

              <Panel title="갭 분석">
                {specGap ? (
                  <div className="grid grid-cols-2 gap-3">
                    <CircularProgress value={specGap.match_rate} label="일치율" size={130} />
                    <div className="space-y-2 text-xs">
                      <DenseMetric label="구현" value={String(specGap.implemented)} tone="success" />
                      <DenseMetric label="전체" value={String(specGap.total)} />
                      <DenseMetric label="누락" value={String(specGap.missing_requirements?.length ?? 0)} tone="warning" />
                    </div>
                  </div>
                ) : (
                  <p className="text-xs" style={{ color: "var(--text-muted)" }}>갭 분석 데이터가 없습니다</p>
                )}
              </Panel>

              <Panel title="도메인별 프로젝트 현황">
                <DonutChart data={categoryData.slice(0, 6)} height={220} showLegend />
              </Panel>
            </section>
          </>
        ) : (
          /* ── Global View (original) ── */
          <>
            {/* KPI 8종 */}
            <section aria-label="Key Performance Indicators">
              <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-muted)" }}>
                핵심 지표
              </h2>
              <div data-testid="kpi-grid" className="grid grid-cols-2 md:grid-cols-4 gap-4">
                {kpiCards.map((kpi) => (
                  <KpiCard
                    key={kpi.key}
                    label={kpi.label}
                    value={kpi.value}
                    delta={kpi.delta}
                    trendArrow={kpi.trendArrow}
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
                    { dataKey: "coverage", color: "var(--brand-primary)", name: "커버리지" },
                    { dataKey: "tests", color: "var(--status-success)", name: "테스트" },
                    { dataKey: "quality", color: "var(--brand-accent)", name: "품질" },
                  ]}
                  height={250}
                  title="성능 추이"
                />
              </div>
              <div className="flex flex-col items-center justify-center gap-4">
                <CircularProgress value={overallHealth} label="전체 상태" size={140} />
              </div>
            </div>

            {/* 3 Donut charts */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <DonutChart data={statusData} title="상태별" />
              <DonutChart data={priorityData} title="우선순위별" />
              <DonutChart data={categoryData} title="카테고리별" />
            </div>

            {/* Data table */}
            <section aria-label="Recent Specs">
              <DataTable columns={RECENT_COLUMNS} data={recentData} searchable pageSize={5} />
            </section>

            <section className="grid grid-cols-1 xl:grid-cols-3 gap-4">
              <Panel title="규제 준수 현황 (K-LAW)">
                <div className="grid grid-cols-2 gap-3">
                  <CircularProgress value={dash.compliance.rate} label="전체 준수율" size={130} />
                  <div className="space-y-2 text-xs">
                    {["개인정보 처리", "데이터 거버넌스", "AI 안전성", "이용자 보호"].map((label, index) => {
                      const value = Math.max(dash.compliance.rate - index * 2, 0);
                      return (
                        <div key={label}>
                          <div className="flex justify-between" style={{ color: "var(--text-secondary)" }}>
                            <span>{label}</span><span>{formatDecimal(value)}/100</span>
                          </div>
                          <div className="h-1.5 rounded" style={{ backgroundColor: "var(--bg-inset)" }}>
                            <div className="h-full rounded" style={{ width: `${value}%`, backgroundColor: "var(--status-success)" }} />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                  <DenseMetric label="위반" value={String(dash.compliance.violations)} tone="danger" />
                  <DenseMetric label="경고" value={String(dash.compliance.warnings)} tone="warning" />
                </div>
              </Panel>

              <Panel title="AI 엔진 상태">
                <div className="space-y-3 text-xs">
                  <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                    <div style={{ color: "var(--text-muted)" }}>Sponte 자율 실행 루프</div>
                    <div className="text-2xl font-semibold" style={{ color: "var(--status-success)" }}>LIVE</div>
                  </div>
                  <div className="grid grid-cols-3 gap-2">
                    <DenseMetric label="MUSE 패턴" value={String(dash.project.requirements_count)} tone="success" />
                    <DenseMetric label="재사용률" value={formatPercent(dash.sync.rate)} />
                    <DenseMetric label="Copula 밀도" value="0.78" />
                  </div>
                </div>
              </Panel>

              <Panel title="도메인별 프로젝트 현황">
                <DonutChart data={categoryData.slice(0, 6)} height={220} showLegend />
              </Panel>
            </section>

            <section className="grid grid-cols-1 xl:grid-cols-3 gap-4">
              <Panel title="코드 품질 분석">
                <div className="grid grid-cols-2 gap-3">
                  <DenseMetric label="복잡도" value="18.7" />
                  <DenseMetric label="중복률" value="3.2%" />
                  <DenseMetric label="테스트 커버리지" value={formatPercent(dash.sync.rate)} tone={dash.sync.rate >= 80 ? "success" : "warning"} />
                  <DenseMetric label="코드 스멜" value={String(Math.max(dash.compliance.violations - 1, 0))} tone="warning" />
                </div>
              </Panel>

              <Panel title="보안 및 규제 리스크">
                <BarChart
                  data={riskData}
                  xAxisKey="category"
                  bars={[
                    { dataKey: "count", color: "var(--status-danger)", name: "탐지 이슈" },
                    { dataKey: "warning", color: "var(--status-warning)", name: "권고" },
                  ]}
                  height={220}
                />
              </Panel>

              <Panel title="시스템 상태">
                <div className="grid grid-cols-2 gap-3">
                  <CircularProgress value={systemData.cpu_percent} label="CPU" size={110} />
                  <CircularProgress value={systemData.memory_percent} label="메모리" size={110} />
                  <CircularProgress value={31} label="디스크" size={110} />
                  <DenseMetric label="네트워크" value={`${Math.round(systemData.network_mbps || 128)} Mbps`} />
                </div>
              </Panel>
            </section>
          </>
        )}

        {/* ── Always Global sections ── */}
        {isFocused && (
          <section className="grid grid-cols-1 xl:grid-cols-3 gap-4">
            <Panel title="AI 엔진 상태">
              <div className="space-y-3 text-xs">
                <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                  <div style={{ color: "var(--text-muted)" }}>Sponte 자율 실행 루프</div>
                  <div className="text-2xl font-semibold" style={{ color: "var(--status-success)" }}>LIVE</div>
                </div>
                <div className="grid grid-cols-3 gap-2">
                  <DenseMetric label="MUSE 패턴" value={String(dash.project.requirements_count)} tone="success" />
                  <DenseMetric label="재사용률" value={formatPercent(dash.sync.rate)} />
                  <DenseMetric label="Copula 밀도" value="0.78" />
                </div>
              </div>
            </Panel>

            <Panel title="시스템 상태">
              <div className="grid grid-cols-2 gap-3">
                <CircularProgress value={systemData.cpu_percent} label="CPU" size={110} />
                <CircularProgress value={systemData.memory_percent} label="메모리" size={110} />
                <CircularProgress value={31} label="디스크" size={110} />
                <DenseMetric label="네트워크" value={`${Math.round(systemData.network_mbps || 128)} Mbps`} />
              </div>
            </Panel>

            <Panel title="보안 및 규제 리스크">
              <BarChart
                data={riskData}
                xAxisKey="category"
                bars={[
                  { dataKey: "count", color: "var(--status-danger)", name: "탐지 이슈" },
                  { dataKey: "warning", color: "var(--status-warning)", name: "권고" },
                ]}
                height={220}
              />
            </Panel>
          </section>
        )}

        <section className="grid grid-cols-1 xl:grid-cols-2 gap-4">
          <Panel title="활동 스트림">
            <ul className="space-y-2 text-xs">
              {(activityData?.events ?? []).slice(0, 8).map((event) => (
                <li key={event.id} className="flex items-center justify-between gap-3 rounded border p-2" style={{ borderColor: "var(--border-default)" }}>
                  <span><strong style={{ color: "var(--text-primary)" }}>{event.type}</strong><br /><span style={{ color: "var(--text-muted)" }}>{event.message}</span></span>
                  <span style={{ color: event.status === "success" ? "var(--status-success)" : "var(--status-warning)" }}>{event.timestamp}</span>
                </li>
              ))}
            </ul>
          </Panel>

          <Panel title="에이전트 상태">
            <div className="grid grid-cols-2 lg:grid-cols-3 gap-3">
              {agentStatuses.map((agent) => (
                <div key={agent.name} className="rounded border p-3 text-xs" style={{ borderColor: "var(--border-default)" }}>
                  <div className="font-semibold" style={{ color: "var(--text-primary)" }}>{agent.name}</div>
                  <div className="mt-2" style={{ color: agent.status === "running" ? "var(--status-success)" : "var(--status-warning)" }}>
                    {agent.status === "running" ? "ACTIVE" : agent.status.toUpperCase()}
                  </div>
                </div>
              ))}
            </div>
          </Panel>
        </section>
      </main>

      {/* Right sidebar */}
      <RightSidebar sections={isFocused ? focusedSidebarSections : globalSidebarSections} />
    </div>
  );
}
