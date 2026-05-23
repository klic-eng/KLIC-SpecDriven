import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { EngineStatusWidget } from "@/components/dashboard/EngineStatusWidget";
import { DomainDonut } from "@/components/dashboard/DomainDonut";
import { LogStream } from "@/components/dashboard/LogStream";
import { ActivityStream } from "@/components/dashboard/ActivityStream";
import { computeKpiValues } from "@/hooks/useKpiData";

/**
 * Overview — Operations Center 메인 뷰
 *
 * fulfills: G-UIR-OV-001 (8 KPI), G-UIR-WF-001 (9단계 띠),
 *           G-UIR-OV-002 (AI 엔진 상태), G-UIR-OV-003 (도메인 도넛),
 *           G-UIR-OV-004 (로그 스트림), G-UIR-WF-003 (드릴다운),
 *           G-UIR-OV-005 (활동 스트림)
 */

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

const DOMAIN_DATA = [
  { domain: "IT", count: 5 },
  { domain: "공공", count: 3 },
  { domain: "금융", count: 2 },
  { domain: "의료", count: 1 },
  { domain: "제조", count: 1 },
  { domain: "건설", count: 0 },
];

const SAMPLE_ACTIVITIES = [
  { id: "1", action: "spec validate", target: "user-auth", ts: "2m ago" },
  { id: "2", action: "test passed", target: "42 tests", ts: "5m ago" },
  { id: "3", action: "quality check", target: "PASS", ts: "12m ago" },
];

export default function Overview() {
  const kpiValues = computeKpiValues(DEFAULT_KPI_INPUT);

  return (
    <div data-testid="view-root" data-view="overview" className="p-6 space-y-6">
      {/* 9단계 워크플로우 띠 */}
      <WorkflowStrip />

      {/* KPI 8종 — 4-col grid */}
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
            />
          ))}
        </div>
      </section>

      {/* 하단 4-col: AI 엔진 + 도메인 도넛 + 로그 + 활동 */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <EngineStatusWidget />
        <DomainDonut data={DOMAIN_DATA} />
        <LogStream />
        <ActivityStream activities={SAMPLE_ACTIVITIES} />
      </div>
    </div>
  );
}
