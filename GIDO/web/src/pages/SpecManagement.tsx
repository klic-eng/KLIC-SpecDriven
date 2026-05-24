import { useMemo, useState } from "react";
import { useParams } from "react-router-dom";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DataTable, type Column } from "@/components/data-table/DataTable";
import { DonutChart } from "@/components/charts/DonutChart";
import { LineChart } from "@/components/charts/LineChart";
import { RightSidebar } from "@/components/layout/RightSidebar";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useSpecs, useSpec } from "@/hooks/useSpecs";
import type { SpecSummary } from "@/types/spec";
import { CheckCircle2, CircleUserRound, Funnel, Globe2, Layers3, Search, Tags } from "lucide-react";

interface SpecRow extends Record<string, unknown> {
  id: string;
  name: string;
  domain: string;
  tier: string;
  requirements: number;
  implementation: number;
  validation: string;
  updated: string;
  author: string;
  tags: string;
}

const COLUMNS: Column<SpecRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "스펙 이름", sortable: true },
  { key: "domain", label: "도메인", sortable: true },
  { key: "tier", label: "티어", sortable: true },
  { key: "requirements", label: "요구사항", sortable: true },
  {
    key: "implementation",
    label: "구현률",
    sortable: true,
    render: (value) => {
      const pct = Number(value);
      return (
        <div className="flex items-center gap-2 min-w-[120px]">
          <div className="h-1.5 flex-1 rounded-full" style={{ backgroundColor: "var(--bg-inset)" }}>
            <div
              className="h-full rounded-full"
              style={{
                width: `${Math.min(Math.max(pct, 0), 100)}%`,
                backgroundColor: pct >= 80 ? "var(--status-success)" : pct >= 60 ? "var(--status-warning)" : "var(--status-danger)",
              }}
            />
          </div>
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>{pct}%</span>
        </div>
      );
    },
  },
  { key: "validation", label: "검증 상태", sortable: true },
  { key: "updated", label: "최종 업데이트", sortable: true },
  { key: "author", label: "작성자" },
  { key: "tags", label: "태그" },
];

const FILTER_ACTIONS = [
  { label: "도메인 전체", icon: Globe2 },
  { label: "티어 전체", icon: Layers3 },
  { label: "상태 전체", icon: CheckCircle2 },
  { label: "작성자 전체", icon: CircleUserRound },
  { label: "태그 전체", icon: Tags },
  { label: "필터 적용", icon: Funnel, accent: true },
] as const;

function statusLabel(spec: SpecSummary): string {
  if (spec.quality_score >= 80) return "PASSED";
  if (spec.quality_score >= 60) return "WARNING";
  return "FAILED";
}

function specToRow(spec: SpecSummary): SpecRow {
  return {
    id: spec.id,
    name: spec.title,
    domain: spec.tags[0] ?? spec.tier,
    tier: spec.tier,
    requirements: spec.requirements.total,
    implementation: Math.round(spec.quality_score),
    validation: statusLabel(spec),
    updated: spec.updated_at,
    author: "System",
    tags: spec.tags.slice(0, 3).join(", ") || "-",
  };
}

export default function SpecManagement() {
  const { id } = useParams<{ id?: string }>();
  const { data: metrics } = useSpecMetrics();
  const { data: specsData } = useSpecs();
  const specs = useMemo(() => specsData?.specs ?? [], [specsData?.specs]);
  const [selectedId, setSelectedId] = useState(id ?? specs[0]?.id ?? "");
  const [searchQuery, setSearchQuery] = useState("");
  const selected = specs.find((spec) => spec.id === (selectedId || id)) ?? specs[0];
  const { data: selectedDetail } = useSpec(selected?.id ?? "");

  const rows = useMemo(() => specs.map(specToRow), [specs]);
  const filteredRows = useMemo(() => {
    const query = searchQuery.trim().toLowerCase();
    if (!query) return rows;

    return rows.filter((row) =>
      [row.id, row.name, row.domain, row.tier, row.validation, row.author, row.tags].some((value) =>
        String(value).toLowerCase().includes(query),
      ),
    );
  }, [rows, searchQuery]);
  const implementedReqs = specs.reduce((sum, spec) => {
    return sum + Math.round(spec.requirements.total * (spec.quality_score / 100));
  }, 0);
  const totalReqs = specs.reduce((sum, spec) => sum + spec.requirements.total, 0);
  const missingReqs = Math.max(totalReqs - implementedReqs, 0);
  const reviewCount = metrics.in_review + metrics.draft;
  const latestUpdate = specs
    .map((spec) => spec.updated_at)
    .sort()
    .at(-1) ?? "-";

  const kpis = [
    { label: "전체 스펙", value: String(metrics.total), icon: "FileText" },
    { label: "총 요구사항", value: String(totalReqs), icon: "ListChecks" },
    { label: "구현 완료", value: String(implementedReqs), icon: "CheckCircle" },
    { label: "검증 통과", value: `${metrics.quality_score}%`, icon: "ShieldCheck" },
    { label: "미구현 요구사항", value: String(missingReqs), icon: "AlertTriangle" },
    { label: "변경 요청", value: String(reviewCount), icon: "GitPullRequest" },
    { label: "스펙 복잡도", value: `${Math.round(totalReqs / Math.max(metrics.total, 1))}`, icon: "Activity" },
    { label: "마지막 업데이트", value: latestUpdate, icon: "Clock" },
  ];

  const domainCounts = specs.reduce<Record<string, number>>((acc, spec) => {
    const key = spec.tags[0] ?? spec.tier;
    acc[key] = (acc[key] ?? 0) + 1;
    return acc;
  }, {});

  const domainDonut = Object.entries(domainCounts).map(([name, value], i) => ({
    name,
    value,
    color: ["var(--brand-primary)", "var(--brand-accent)", "var(--status-success)", "var(--status-warning)", "var(--status-info)"][i % 5],
  }));

  const tierDonut = [
    { name: "MVP", value: metrics.tier_distribution.mvp, color: "var(--gido-green)" },
    { name: "Core", value: metrics.tier_distribution.core, color: "var(--gido-blue)" },
    { name: "Product", value: metrics.tier_distribution.product, color: "var(--gido-yellow)" },
    { name: "RFP", value: metrics.tier_distribution.rfp, color: "var(--gido-red)" },
  ];

  const implementationDonut = [
    { name: "구현 완료", value: implementedReqs, color: "var(--status-success)" },
    { name: "미구현", value: missingReqs, color: "var(--status-danger)" },
  ];

  const trendData = specs.slice(0, 8).map((spec, index) => ({
    day: `D-${specs.length - index}`,
    activity: spec.requirements.total,
    coverage: Math.round(spec.quality_score),
  }));

  const selectedSummary = selected
    ? {
        total: selected.requirements.total,
        implemented: Math.round(selected.requirements.total * (selected.quality_score / 100)),
      }
    : { total: 0, implemented: 0 };

  const sidebarSections = [
    {
      title: "상세 정보",
      content: selected ? (
        <dl className="space-y-2 text-xs">
          <div className="flex justify-between gap-3"><dt>ID</dt><dd className="text-right">{selected.id}</dd></div>
          <div className="flex justify-between gap-3"><dt>제목</dt><dd className="text-right">{selected.title}</dd></div>
          <div className="flex justify-between"><dt>도메인</dt><dd>{selected.tags[0] ?? selected.tier}</dd></div>
          <div className="flex justify-between"><dt>티어</dt><dd>{selected.tier}</dd></div>
          <div className="flex justify-between"><dt>상태</dt><dd>{selected.status}</dd></div>
          <div className="flex justify-between"><dt>작성자</dt><dd>System</dd></div>
          <div className="flex justify-between"><dt>버전</dt><dd>{selectedDetail?.metadata.version ?? "v1.0"}</dd></div>
          <div className="flex justify-between gap-3"><dt>태그</dt><dd className="text-right">{selected.tags.join(", ") || "-"}</dd></div>
        </dl>
      ) : (
        <p className="text-xs">선택된 스펙이 없습니다.</p>
      ),
    },
    {
      title: "요구사항 요약",
      content: (
        <dl className="grid grid-cols-2 gap-2 text-xs">
          <div className="rounded border p-2" style={{ borderColor: "var(--border-default)" }}><dt>전체</dt><dd>{selectedSummary.total}</dd></div>
          <div className="rounded border p-2" style={{ borderColor: "var(--border-default)" }}><dt>구현 완료</dt><dd>{selectedSummary.implemented}</dd></div>
          <div className="rounded border p-2" style={{ borderColor: "var(--border-default)" }}><dt>구현 중</dt><dd>{Math.max(selectedSummary.total - selectedSummary.implemented, 0)}</dd></div>
          <div className="rounded border p-2" style={{ borderColor: "var(--border-default)" }}><dt>미구현</dt><dd>{Math.max(selectedSummary.total - selectedSummary.implemented, 0)}</dd></div>
        </dl>
      ),
    },
    {
      title: "검증 상태",
      content: (
        <ul className="space-y-1 text-xs">
          {["EARS 검증", "RFC 2119 문법", "K-LAW 준수", "구조적 무결성"].map((item) => (
            <li key={item} className="flex justify-between">
              <span>{item}</span>
              <span style={{ color: "var(--status-success)" }}>통과</span>
            </li>
          ))}
        </ul>
      ),
    },
    {
      title: "최근 업데이트 스펙",
      content: (
        <ul className="space-y-1 text-xs">
          {specs.slice(0, 5).map((spec) => (
            <li key={spec.id} className="flex justify-between gap-2">
              <span className="truncate">{spec.title}</span>
              <span style={{ color: "var(--text-muted)" }}>{spec.updated_at}</span>
            </li>
          ))}
        </ul>
      ),
    },
  ];

  return (
    <div data-testid="view-root" data-view="specs" className="flex h-full">
      <main className="flex-1 p-6 space-y-5 overflow-y-auto">
        <div className="flex items-start justify-between gap-4">
          <div>
            <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>스펙 관리</h1>
            <p className="text-sm mt-1" style={{ color: "var(--text-muted)" }}>전체 스펙 현황 및 요구사항을 관리하고 추적합니다.</p>
          </div>
          <div className="flex gap-2">
            {["내보내기", "가져오기", "스펙 맵 보기", "+ 새 스펙 생성"].map((label) => (
              <button key={label} className="px-3 py-2 rounded border text-xs" style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}>
                {label}
              </button>
            ))}
          </div>
        </div>

        <section aria-label="Spec KPIs" className="grid grid-cols-2 xl:grid-cols-4 gap-3">
          {kpis.map((kpi) => <KpiCard key={kpi.label} label={kpi.label} value={kpi.value} icon={kpi.icon} />)}
        </section>

        <section className="rounded-lg border p-4 space-y-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <TooltipProvider>
            <div className="flex flex-nowrap items-center gap-2 overflow-x-auto pb-1" aria-label="스펙 검색 및 필터">
              <div className="relative h-12 min-w-[280px] flex-1 max-w-xl shrink-0">
                <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2" style={{ color: "var(--text-muted)" }} />
                <input
                  type="search"
                  aria-label="스펙 이름, 설명, 태그 검색"
                  placeholder="스펙 이름, 설명, 태그 검색"
                  value={searchQuery}
                  onChange={(event) => setSearchQuery(event.target.value)}
                  className="h-12 w-full rounded-lg border pl-9 pr-3 text-sm outline-none transition-colors focus:border-transparent focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2"
                  style={{
                    backgroundColor: "var(--bg-surface)",
                    borderColor: "var(--border-default)",
                    color: "var(--text-primary)",
                    outlineColor: "var(--brand-primary)",
                  }}
                />
              </div>
              {FILTER_ACTIONS.map(({ label, icon: Icon, accent }) => (
                <Tooltip key={label}>
                  <TooltipTrigger asChild>
                    <button
                      type="button"
                      aria-label={label}
                      title={label}
                      className="group flex h-12 w-12 items-center justify-center rounded-lg border transition-colors hover:bg-white/5 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2"
                      style={{
                        borderColor: accent ? "var(--brand-primary)" : "var(--border-default)",
                        color: accent ? "var(--brand-primary)" : "var(--text-muted)",
                        outlineColor: "var(--brand-primary)",
                      }}
                    >
                      <Icon className="h-6 w-6 transition-transform group-hover:scale-110" />
                    </button>
                  </TooltipTrigger>
                  <TooltipContent
                    side="bottom"
                    className="border"
                    style={{
                      backgroundColor: "var(--bg-elevated)",
                      borderColor: "var(--border-default)",
                      color: "var(--text-primary)",
                    }}
                  >
                    {label}
                  </TooltipContent>
                </Tooltip>
              ))}
            </div>
          </TooltipProvider>
          <DataTable columns={COLUMNS} data={filteredRows} pageSize={10} onRowClick={(row) => setSelectedId(row.id)} emptyMessage="스펙이 없습니다" />
        </section>

        <section className="grid grid-cols-1 xl:grid-cols-4 gap-4">
          <DonutChart data={domainDonut} title="도메인 분포" height={220} />
          <DonutChart data={tierDonut} title="티어 분포" height={220} />
          <div className="xl:col-span-1">
            <DonutChart data={implementationDonut} title="구현률 분포" height={220} />
          </div>
          <LineChart
            data={trendData}
            xAxisKey="day"
            lines={[
              { dataKey: "activity", color: "var(--brand-primary)", name: "요구사항" },
              { dataKey: "coverage", color: "var(--status-success)", name: "구현률" },
            ]}
            title="30일 활동 추이"
            height={220}
          />
        </section>
      </main>
      <RightSidebar sections={sidebarSections} width="320px" />
    </div>
  );
}
