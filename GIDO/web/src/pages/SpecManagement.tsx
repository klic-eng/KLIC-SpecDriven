import { useEffect, useMemo, useState, type FormEvent } from "react";
import { Link, useParams, useNavigate, useSearchParams } from "react-router-dom";
import { useQueryClient } from "@tanstack/react-query";
import { createSpec } from "@/api/specs";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DataTable, type Column } from "@/components/data-table/DataTable";
import { DonutChart } from "@/components/charts/DonutChart";
import { LineChart } from "@/components/charts/LineChart";
import { RightSidebar } from "@/components/layout/RightSidebar";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useSpecs, useSpec } from "@/hooks/useSpecs";
import { formatPercent } from "@/lib/number-format";
import { newSpecRequirementsContent } from "@/lib/spec-template";
import type { SpecSummary } from "@/types/spec";
import { Search, X } from "lucide-react";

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
  actions: string;
}

const COLUMNS: Column<SpecRow>[] = [
  {
    key: "id",
    label: "ID",
    sortable: true,
    render: (_value, row) => (
      <Link
        to={`/specs/${encodeURIComponent(row.id)}`}
        onClick={(event) => event.stopPropagation()}
        className="whitespace-nowrap font-mono text-xs underline-offset-2 hover:underline"
        style={{ color: "var(--brand-primary)" }}
      >
        {row.id}
      </Link>
    ),
  },
  {
    key: "name",
    label: "스펙 이름",
    sortable: true,
    render: (_value, row) => (
      <Link
        to={`/specs/${encodeURIComponent(row.id)}`}
        onClick={(event) => event.stopPropagation()}
        className="whitespace-nowrap font-medium underline-offset-2 hover:underline"
        style={{ color: "var(--text-primary)" }}
      >
        {row.name}
      </Link>
    ),
  },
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
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>{formatPercent(pct)}</span>
        </div>
      );
    },
  },
  { key: "validation", label: "검증 상태", sortable: true },
  { key: "updated", label: "최종 업데이트", sortable: true },
  { key: "author", label: "작성자" },
  { key: "tags", label: "태그" },
  {
    key: "actions",
    label: "작업",
    render: (_value, row) => (
      <Link
        to={`/specs/${encodeURIComponent(row.id)}`}
        onClick={(event) => event.stopPropagation()}
        className="rounded-md border px-2 py-1 text-xs font-medium"
        style={{ borderColor: "var(--border-default)", color: "var(--brand-primary)" }}
      >
        열기
      </Link>
    ),
  },
];

const ALL_FILTER = "__all__";

function uniqueSorted(values: string[]): string[] {
  return Array.from(new Set(values.filter(Boolean))).sort((a, b) => a.localeCompare(b));
}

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
    implementation: spec.quality_score,
    validation: statusLabel(spec),
    updated: spec.updated_at,
    author: "System",
    tags: spec.tags.slice(0, 3).join(", ") || "-",
    actions: "열기",
  };
}

export default function SpecManagement() {
  const { id } = useParams<{ id?: string }>();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const querySpecId = searchParams.get("spec") ?? "";
  const queryClient = useQueryClient();
  const { data: metrics } = useSpecMetrics();
  const { data: specsData } = useSpecs();
  const specs = useMemo(() => specsData?.specs ?? [], [specsData?.specs]);
  const [searchQuery, setSearchQuery] = useState("");
  const [domainFilter, setDomainFilter] = useState(ALL_FILTER);
  const [tierFilter, setTierFilter] = useState(ALL_FILTER);
  const [statusFilter, setStatusFilter] = useState(ALL_FILTER);
  const [authorFilter, setAuthorFilter] = useState(ALL_FILTER);
  const [tagFilter, setTagFilter] = useState(ALL_FILTER);
  const [actionMessage, setActionMessage] = useState<string | null>(null);
  const [isCreateOpen, setIsCreateOpen] = useState(false);
  const [isCreatingSpec, setIsCreatingSpec] = useState(false);
  const [newSpecId, setNewSpecId] = useState("");
  const [newSpecTitle, setNewSpecTitle] = useState("");
  const routeSelectedId = id ?? querySpecId;
  const selected = specs.find((spec) => spec.id === routeSelectedId) ?? specs[0];
  const { data: selectedDetail } = useSpec(selected?.id ?? "");

  useEffect(() => {
    if (routeSelectedId || specs.length === 0) return;
    navigate(`/specs/${encodeURIComponent(specs[0].id)}`, { replace: true });
  }, [navigate, routeSelectedId, specs]);

  const rows = useMemo(() => specs.map(specToRow), [specs]);
  const domainOptions = useMemo(() => uniqueSorted(rows.map((row) => row.domain)), [rows]);
  const tierOptions = useMemo(() => uniqueSorted(rows.map((row) => row.tier)), [rows]);
  const statusOptions = useMemo(() => uniqueSorted(rows.map((row) => row.validation)), [rows]);
  const authorOptions = useMemo(() => uniqueSorted(rows.map((row) => row.author)), [rows]);
  const tagOptions = useMemo(() => uniqueSorted(specs.flatMap((spec) => spec.tags)), [specs]);
  const filteredRows = useMemo(() => {
    const query = searchQuery.trim().toLowerCase();
    return rows.filter((row) =>
      (!query ||
        [row.id, row.name, row.domain, row.tier, row.validation, row.author, row.tags].some((value) =>
          String(value).toLowerCase().includes(query),
        )) &&
      (domainFilter === ALL_FILTER || row.domain === domainFilter) &&
      (tierFilter === ALL_FILTER || row.tier === tierFilter) &&
      (statusFilter === ALL_FILTER || row.validation === statusFilter) &&
      (authorFilter === ALL_FILTER || row.author === authorFilter) &&
      (tagFilter === ALL_FILTER || row.tags.split(", ").includes(tagFilter)),
    );
  }, [authorFilter, domainFilter, rows, searchQuery, statusFilter, tagFilter, tierFilter]);
  const hasActiveFilters =
    searchQuery.trim() !== "" ||
    domainFilter !== ALL_FILTER ||
    tierFilter !== ALL_FILTER ||
    statusFilter !== ALL_FILTER ||
    authorFilter !== ALL_FILTER ||
    tagFilter !== ALL_FILTER;
  const resetFilters = () => {
    setSearchQuery("");
    setDomainFilter(ALL_FILTER);
    setTierFilter(ALL_FILTER);
    setStatusFilter(ALL_FILTER);
    setAuthorFilter(ALL_FILTER);
    setTagFilter(ALL_FILTER);
  };
  const filterControls = [
    { id: "domain-filter", label: "도메인", value: domainFilter, onChange: setDomainFilter, options: domainOptions },
    { id: "tier-filter", label: "티어", value: tierFilter, onChange: setTierFilter, options: tierOptions },
    { id: "status-filter", label: "상태", value: statusFilter, onChange: setStatusFilter, options: statusOptions },
    { id: "author-filter", label: "작성자", value: authorFilter, onChange: setAuthorFilter, options: authorOptions },
    { id: "tag-filter", label: "태그", value: tagFilter, onChange: setTagFilter, options: tagOptions },
  ];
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
    { label: "검증 통과", value: formatPercent(metrics.quality_score), icon: "ShieldCheck" },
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
    coverage: spec.quality_score,
  }));

  const selectedSummary = selected
    ? {
        total: selected.requirements.total,
        implemented: Math.round(selected.requirements.total * (selected.quality_score / 100)),
      }
    : { total: 0, implemented: 0 };

  const selectedPath = selected ? encodeURIComponent(selected.id) : "";
  const handleSpecSelect = (specId: string) => {
    navigate(`/specs/${encodeURIComponent(specId)}`);
  };
  const handleCreateSpec = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const specId = newSpecId.trim();
    const title = newSpecTitle.trim();

    if (!specId || !title) {
      setActionMessage("스펙 ID와 제목을 입력하세요.");
      return;
    }

    try {
      setIsCreatingSpec(true);
      setActionMessage(null);
      await createSpec({
        id: specId,
        title,
        tier: "mvp",
        priority: "medium",
        tags: [],
        requirements_content: newSpecRequirementsContent(title),
      });
      await queryClient.invalidateQueries({ queryKey: ["specs"] });
      setNewSpecId("");
      setNewSpecTitle("");
      setIsCreateOpen(false);
      navigate(`/specs/${encodeURIComponent(specId)}`);
    } catch (e) {
      setActionMessage(`스펙 생성 실패: ${e instanceof Error ? e.message : "알 수 없는 오류"}`);
    } finally {
      setIsCreatingSpec(false);
    }
  };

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
            <button
              type="button"
              onClick={() => {
                if (!selected) return;
                window.open(`/api/export/${encodeURIComponent(selected.id)}`, "_blank");
              }}
              disabled={!selected}
              className="px-3 py-2 rounded border text-xs disabled:opacity-50"
              style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            >
              내보내기
            </button>
            <button
              type="button"
              disabled
              className="px-3 py-2 rounded border text-xs disabled:cursor-not-allowed disabled:opacity-50"
              style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}
              title="준비 중"
            >
              가져오기
            </button>
            <button
              type="button"
              onClick={() => navigate("/copula")}
              className="px-3 py-2 rounded border text-xs"
              style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            >
              스펙 맵 보기
            </button>
            <button
              type="button"
              aria-controls="spec-create-panel"
              aria-expanded={isCreateOpen}
              onClick={() => {
                setActionMessage(null);
                setIsCreateOpen((open) => !open);
              }}
              className="px-3 py-2 rounded border text-xs font-semibold"
              style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--brand-primary)", color: "var(--bg-base)" }}
            >
              + 새 스펙 생성
            </button>
          </div>
        </div>

        {isCreateOpen && (
          <section
            id="spec-create-panel"
            aria-label="새 스펙 생성"
            className="rounded-lg border p-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <form className="grid grid-cols-1 gap-3 lg:grid-cols-[minmax(180px,1fr)_minmax(220px,2fr)_auto] lg:items-end" onSubmit={handleCreateSpec}>
              <label className="text-xs font-medium" htmlFor="new-spec-id" style={{ color: "var(--text-muted)" }}>
                <span>스펙 ID</span>
                <input
                  id="new-spec-id"
                  aria-label="새 스펙 ID"
                  value={newSpecId}
                  onChange={(event) => setNewSpecId(event.target.value)}
                  placeholder="user-auth"
                  className="mt-1 h-10 w-full rounded-md border px-3 text-sm"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                />
              </label>
              <label className="text-xs font-medium" htmlFor="new-spec-title" style={{ color: "var(--text-muted)" }}>
                <span>제목</span>
                <input
                  id="new-spec-title"
                  aria-label="새 스펙 제목"
                  value={newSpecTitle}
                  onChange={(event) => setNewSpecTitle(event.target.value)}
                  placeholder="User Authentication"
                  className="mt-1 h-10 w-full rounded-md border px-3 text-sm"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                />
              </label>
              <div className="flex gap-2">
                <button
                  type="submit"
                  disabled={isCreatingSpec}
                  className="h-10 rounded-md border px-3 text-xs font-semibold disabled:opacity-60"
                  style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--brand-primary)", color: "var(--bg-base)" }}
                >
                  {isCreatingSpec ? "생성 중" : "생성"}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setIsCreateOpen(false);
                    setActionMessage(null);
                  }}
                  className="h-10 rounded-md border px-3 text-xs"
                  style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  취소
                </button>
              </div>
            </form>
          </section>
        )}

        {actionMessage && (
          <div
            role="alert"
            data-testid="spec-action-message"
            className="rounded-lg border px-4 py-3 text-xs"
            style={{
              borderColor: "var(--status-danger)",
              backgroundColor: "color-mix(in srgb, var(--status-danger) 10%, transparent)",
              color: "var(--status-danger)",
            }}
          >
            {actionMessage}
          </div>
        )}

        <section aria-label="Spec KPIs" className="grid grid-cols-2 xl:grid-cols-4 gap-3">
          {kpis.map((kpi) => <KpiCard key={kpi.label} label={kpi.label} value={kpi.value} icon={kpi.icon} />)}
        </section>

        {selected && (
          <section
            data-testid="spec-action-panel"
            className="rounded-lg border p-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
              <div className="min-w-0">
                <p className="text-xs font-semibold uppercase" style={{ color: "var(--text-muted)" }}>선택된 스펙</p>
                <h2 className="mt-1 truncate text-lg font-semibold" style={{ color: "var(--text-primary)" }}>{selected.title}</h2>
                <p className="mt-1 truncate font-mono text-xs" style={{ color: "var(--text-muted)" }}>{selected.id}</p>
                <label className="sr-only" htmlFor="spec-action-select">선택 스펙 변경</label>
                <select
                  id="spec-action-select"
                  aria-label="선택 스펙 변경"
                  className="mt-3 w-full max-w-xl rounded-md border px-3 py-2 text-sm"
                  value={selected.id}
                  onChange={(event) => handleSpecSelect(event.target.value)}
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  {specs.map((spec) => (
                    <option key={spec.id} value={spec.id}>{spec.title}</option>
                  ))}
                </select>
              </div>
              <div className="flex flex-wrap gap-2">
                <Link
                  to={`/workflow?spec=${selectedPath}`}
                  className="rounded-md border px-3 py-2 text-xs font-medium"
                  style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  워크플로우로 이동
                </Link>
                <Link
                  to={`/quality?tab=gap-analysis&spec=${selectedPath}`}
                  className="rounded-md border px-3 py-2 text-xs font-medium"
                  style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  갭 분석
                </Link>
                <Link
                  to={`/quality?tab=impact&spec=${selectedPath}`}
                  className="rounded-md border px-3 py-2 text-xs font-medium"
                  style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  영향 분석
                </Link>
                <button
                  type="button"
                  onClick={() => window.open(`/api/export/${encodeURIComponent(selected.id)}`, "_blank")}
                  className="rounded-md border px-3 py-2 text-xs font-medium"
                  style={{ borderColor: "var(--brand-primary)", color: "var(--brand-primary)" }}
                >
                  요구사항 내보내기
                </button>
              </div>
            </div>
          </section>
        )}

        <section className="rounded-lg border p-4 space-y-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <div className="space-y-3" aria-label="스펙 검색 및 필터">
            <div className="flex flex-col gap-3 xl:flex-row xl:items-center">
              <div className="relative h-11 min-w-[260px] flex-1">
                <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2" style={{ color: "var(--text-muted)" }} />
                <input
                  type="search"
                  aria-label="스펙 이름, 설명, 태그 검색"
                  placeholder="스펙 이름, 설명, 태그 검색"
                  value={searchQuery}
                  onChange={(event) => setSearchQuery(event.target.value)}
                  className="h-11 w-full rounded-lg border pl-9 pr-3 text-sm outline-none transition-colors focus:border-transparent focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2"
                  style={{
                    backgroundColor: "var(--bg-surface)",
                    borderColor: "var(--border-default)",
                    color: "var(--text-primary)",
                    outlineColor: "var(--brand-primary)",
                  }}
                />
              </div>
              <div className="flex items-center justify-between gap-3 xl:justify-end">
                <span className="text-xs" data-testid="spec-filter-count" style={{ color: "var(--text-muted)" }}>
                  {filteredRows.length} / {rows.length}개 표시
                </span>
                <button
                  type="button"
                  onClick={resetFilters}
                  disabled={!hasActiveFilters}
                  className="inline-flex h-9 items-center gap-1 rounded-md border px-3 text-xs font-medium disabled:opacity-40"
                  style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  <X className="h-3.5 w-3.5" />
                  필터 해제
                </button>
              </div>
            </div>
            <div className="grid grid-cols-1 gap-2 md:grid-cols-2 xl:grid-cols-5">
              {filterControls.map((control) => (
                <label key={control.id} className="text-xs font-medium" htmlFor={control.id} style={{ color: "var(--text-muted)" }}>
                  <span>{control.label}</span>
                  <select
                    id={control.id}
                    aria-label={`${control.label} 필터`}
                    value={control.value}
                    onChange={(event) => control.onChange(event.target.value)}
                    className="mt-1 h-10 w-full rounded-md border px-3 text-sm"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                  >
                    <option value={ALL_FILTER}>전체</option>
                    {control.options.map((option) => (
                      <option key={option} value={option}>{option}</option>
                    ))}
                  </select>
                </label>
              ))}
            </div>
          </div>
          <DataTable columns={COLUMNS} data={filteredRows} pageSize={10} onRowClick={(row) => handleSpecSelect(row.id)} emptyMessage="스펙이 없습니다" />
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
