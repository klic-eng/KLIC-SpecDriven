import { useMemo } from "react";
import { Link } from "react-router-dom";
import { DonutChart } from "@/components/charts/DonutChart";
import { DataTable, type Column } from "@/components/data-table/DataTable";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { useQualityByCategory } from "@/hooks/useQualityByCategory";
import { useQualityDashboard } from "@/hooks/useQualityDashboard";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useSpecs } from "@/hooks/useSpecs";
import { formatDecimal, formatPercent } from "@/lib/number-format";

interface SpecRow extends Record<string, unknown> {
  id: string;
  name: string;
  category: string;
  status: string;
  coverage: number;
  updated: string;
}

const SPEC_COLUMNS: Column<SpecRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "이름", sortable: true },
  { key: "category", label: "카테고리", sortable: true },
  { key: "status", label: "상태" },
  { key: "coverage", label: "커버리지", sortable: true, render: (value) => formatPercent(Number(value)) },
  { key: "updated", label: "수정일", sortable: true },
];

export function QualityOverviewPanel() {
  const { data: qd } = useQualityDashboard();
  const { data: catData } = useQualityByCategory();
  const { data: metrics } = useSpecMetrics();
  const { data: specsResponse, isLoading } = useSpecs();
  const hasRequirements = qd.total_requirements > 0;

  const specTableData: SpecRow[] = useMemo(() => {
    if (!specsResponse?.specs?.length) return [];
    return specsResponse.specs.map((spec) => ({
      id: spec.id,
      name: spec.title,
      category: spec.tags.length > 0 ? spec.tags[0] : spec.tier,
      status: spec.status === "approved"
        ? "active"
        : spec.status === "review"
          ? "review"
          : spec.status === "implemented"
            ? "closed"
            : "draft",
      coverage: spec.quality_score,
      updated: spec.updated_at,
    }));
  }, [specsResponse]);

  // Page-level 4 KPIs (전체 요구사항/통과율/컴플라이언스/품질 게이트) moved to QualityCompliance.tsx
  // and shown across all tabs. Quality tab keeps 2 secondary KPIs as detail context.
  const quickStats = [
    { label: "커버됨", value: hasRequirements ? String(qd.covered_requirements) : "--", icon: "CheckCircle" },
    { label: "드리프트 점수", value: hasRequirements ? formatDecimal(qd.defect_rate) : "--", icon: "TrendingUp" },
  ];

  const statusData = [
    { name: "활성", value: metrics.approved, color: "var(--status-success)" },
    { name: "검토", value: metrics.in_review, color: "var(--status-warning)" },
    { name: "초안", value: metrics.draft, color: "var(--status-info)" },
    { name: "종료", value: metrics.closed, color: "var(--text-muted)" },
  ];

  const priorityData = [
    { name: "MVP", value: metrics.tier_distribution.mvp, color: "var(--gido-green)" },
    { name: "Core", value: metrics.tier_distribution.core, color: "var(--gido-blue)" },
    { name: "Product", value: metrics.tier_distribution.product, color: "var(--gido-yellow)" },
    { name: "RFP", value: metrics.tier_distribution.rfp, color: "var(--gido-red)" },
  ];

  const categoryDonut = catData.categories.map((category, index) => ({
    name: category.name,
    value: category.spec_count,
    color: index % 2 === 0 ? "var(--brand-primary)" : "var(--brand-accent)",
  }));

  return (
    <section data-testid="quality-overview-panel" className="mt-4 space-y-4">
      <div className="grid grid-cols-2 gap-3">
        {quickStats.map((stat) => (
          <KpiCard key={stat.label} label={stat.label} value={stat.value} icon={stat.icon} />
        ))}
      </div>

      <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
        <DonutChart data={statusData} title="상태별" />
        <DonutChart data={priorityData} title="우선순위별" />
        <DonutChart data={categoryDonut} title="카테고리별" />
      </div>

      {isLoading ? (
        <div className="rounded-lg border p-6 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}>스펙 로딩 중...</div>
      ) : specTableData.length > 0 ? (
        <DataTable columns={SPEC_COLUMNS} data={specTableData} searchable pageSize={5} />
      ) : (
        <section
          className="rounded-lg border p-8 text-center"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <p className="text-sm" style={{ color: "var(--text-muted)" }}>표시할 스펙이 없습니다</p>
          <Link to="/specs" className="mt-2 inline-block text-xs underline" style={{ color: "var(--brand-primary)" }}>
            스펙 목록 →
          </Link>
        </section>
      )}
    </section>
  );
}
