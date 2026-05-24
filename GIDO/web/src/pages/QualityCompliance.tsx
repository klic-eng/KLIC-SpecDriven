import { useMemo } from "react";
import { useSearchParams } from "react-router-dom";
import { Tabs, TabsList, TabsTrigger, TabsContent } from "@/components/ui/tabs";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DonutChart } from "@/components/charts/DonutChart";
import { DataTable } from "@/components/data-table/DataTable";
import { HeatmapGrid } from "@/components/charts/HeatmapGrid";
import { SyncStatusTree } from "@/components/charts/SyncStatusTree";
import type { SyncNode } from "@/components/charts/SyncStatusTree";
import { useQualityDashboard } from "@/hooks/useQualityDashboard";
import { useQualityByCategory } from "@/hooks/useQualityByCategory";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useSpecs } from "@/hooks/useSpecs";
import { useGap } from "@/hooks/useGap";
import { useSync } from "@/hooks/useSync";
import {
  ShieldCheck,
  Scale,
  BarChart3,
  GitBranch,
  RefreshCw,
} from "lucide-react";
import ReactFlow from "reactflow";
import type { Node, Edge } from "reactflow";
import { Background, Controls } from "reactflow";
import "reactflow/dist/style.css";
import type { Column } from "@/components/data-table/DataTable";

const TAB_ITEMS = [
  { id: "quality", label: "품질", icon: ShieldCheck },
  { id: "security", label: "보안", icon: ShieldCheck },
  { id: "compliance", label: "컴플라이언스", icon: Scale },
  { id: "gap-analysis", label: "갭 분석", icon: BarChart3 },
  { id: "impact", label: "영향도", icon: GitBranch },
  { id: "sync-status", label: "동기화 상태", icon: RefreshCw },
] as const;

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
  { key: "coverage", label: "커버리지", sortable: true },
  { key: "updated", label: "수정일", sortable: true },
];

const SPEC_DATA_FALLBACK: SpecRow[] = [
  { id: "REQ-001", name: "User Authentication", category: "Functional", status: "active", coverage: 92, updated: "2h ago" },
  { id: "REQ-002", name: "Data Encryption", category: "Security", status: "active", coverage: 100, updated: "1d ago" },
  { id: "REQ-003", name: "API Rate Limiting", category: "Performance", status: "review", coverage: 78, updated: "4h ago" },
  { id: "REQ-004", name: "Audit Logging", category: "Non-Functional", status: "draft", coverage: 45, updated: "2d ago" },
  { id: "REQ-005", name: "Payment Processing", category: "Functional", status: "active", coverage: 88, updated: "6h ago" },
  { id: "REQ-006", name: "Error Handling", category: "Non-Functional", status: "closed", coverage: 100, updated: "3d ago" },
  { id: "REQ-007", name: "Session Management", category: "Security", status: "active", coverage: 95, updated: "1h ago" },
  { id: "REQ-008", name: "Search Functionality", category: "Functional", status: "review", coverage: 60, updated: "8h ago" },
];

const HEATMAP_DATA_FALLBACK = [
  { row: "Auth", col: "Coverage", value: 0.92 },
  { row: "Auth", col: "Tests", value: 0.78 },
  { row: "Auth", col: "Security", value: 0.95 },
  { row: "API", col: "Coverage", value: 0.65 },
  { row: "API", col: "Tests", value: 0.88 },
  { row: "API", col: "Security", value: 0.72 },
  { row: "Payment", col: "Coverage", value: 0.88 },
  { row: "Payment", col: "Tests", value: 0.92 },
  { row: "Payment", col: "Security", value: 0.85 },
  { row: "Search", col: "Coverage", value: 0.60 },
  { row: "Search", col: "Tests", value: 0.45 },
  { row: "Search", col: "Security", value: 0.55 },
];

const SYNC_ITEMS_FALLBACK: SyncNode[] = [
  { id: "spec", label: "스펙", status: "synced" as const, children: [
    { id: "requirements", label: "요구사항", status: "synced" as const },
    { id: "acceptance", label: "수용기준", status: "pending" as const },
  ]},
  { id: "code", label: "Code", status: "synced" as const, children: [
    { id: "tests", label: "테스트", status: "error" as const },
    { id: "coverage", label: "커버리지", status: "synced" as const },
  ]},
  { id: "quality", label: "Quality", status: "synced" as const, children: [
    { id: "gates", label: "게이트", status: "synced" as const },
  ]},
];

// TODO: connect to /api/copula/graph — dependency graph data source
const DEP_NODES: Node[] = [
  { id: "auth", data: { label: "Auth" }, position: { x: 0, y: 0 } },
  { id: "api", data: { label: "API" }, position: { x: 200, y: 0 } },
  { id: "payment", data: { label: "Payment" }, position: { x: 100, y: 120 } },
  { id: "search", data: { label: "Search" }, position: { x: 300, y: 120 } },
];

const DEP_EDGES: Edge[] = [
  { id: "auth-api", source: "auth", target: "api" },
  { id: "auth-payment", source: "auth", target: "payment" },
  { id: "api-search", source: "api", target: "search" },
  { id: "payment-api", source: "payment", target: "api" },
];

export default function QualityCompliance() {
  const [searchParams, setSearchParams] = useSearchParams();
  const requestedTab = searchParams.get("tab") ?? "quality";
  const activeTab = TAB_ITEMS.some((tab) => tab.id === requestedTab) ? requestedTab : "quality";
  const { data: qd } = useQualityDashboard();
  const { data: catData } = useQualityByCategory();
  const { data: metrics } = useSpecMetrics();

  // API-backed data hooks
  const { data: specsResponse } = useSpecs();
  const { data: gapResponse } = useGap();
  const { data: syncResponse } = useSync();

  // Map SpecSummary[] → SpecRow[] for the data table
  const specTableData: SpecRow[] = useMemo(() => {
    if (!specsResponse?.specs?.length) return SPEC_DATA_FALLBACK;
    return specsResponse.specs.map((s) => ({
      id: s.id,
      name: s.title,
      category: s.tags.length > 0 ? s.tags[0] : s.tier,
      status: s.status === "approved" ? "active" : s.status === "review" ? "review" : s.status === "implemented" ? "closed" : "draft",
      coverage: Math.round(s.quality_score),
      updated: s.updated_at,
    }));
  }, [specsResponse]);

  // Transform GapAnalysisResponse → HeatmapCell[]
  const heatmapData = useMemo(() => {
    if (!gapResponse?.specs?.length) return HEATMAP_DATA_FALLBACK;
    const cols = ["Match Rate", "Implemented", "Missing"];
    const cells: { row: string; col: string; value: number }[] = [];
    for (const spec of gapResponse.specs) {
      const rowLabel = spec.id;
      cells.push({ row: rowLabel, col: cols[0], value: spec.match_rate / 100 });
      cells.push({ row: rowLabel, col: cols[1], value: spec.total > 0 ? spec.implemented / spec.total : 0 });
      cells.push({ row: rowLabel, col: cols[2], value: spec.total > 0 ? (spec.total - spec.implemented) / spec.total : 0 });
    }
    return cells.length > 0 ? cells : HEATMAP_DATA_FALLBACK;
  }, [gapResponse]);

  // Transform SyncResponse → SyncNode[]
  const syncItems: SyncNode[] = useMemo(() => {
    if (!syncResponse) return SYNC_ITEMS_FALLBACK;
    const children: SyncNode[] = [];
    if (syncResponse.implemented.length > 0) {
      children.push({
        id: "sync-implemented",
        label: `구현됨 (${syncResponse.implemented.length})`,
        status: "synced" as const,
      });
    }
    if (syncResponse.missing.length > 0) {
      children.push({
        id: "sync-missing",
        label: `미구현 (${syncResponse.missing.length})`,
        status: "error" as const,
      });
    }
    if (syncResponse.orphans.length > 0) {
      children.push({
        id: "sync-orphans",
        label: `고아 코드 (${syncResponse.orphans.length})`,
        status: "pending" as const,
      });
    }
    if (children.length === 0) return SYNC_ITEMS_FALLBACK;
    return [
      {
        id: "sync-root",
        label: `동기화 (${Math.round(syncResponse.status.rate)}%)`,
        status: syncResponse.status.rate >= 0.9 ? "synced" as const : syncResponse.status.rate >= 0.7 ? "pending" as const : "error" as const,
        children,
      },
    ];
  }, [syncResponse]);

  const quickStats = [
    { label: "전체 요구사항", value: String(qd.total_requirements), icon: "FileText" },
    { label: "커버됨", value: String(qd.covered_requirements), icon: "CheckCircle" },
    { label: "테스트 통과율", value: `${qd.pass_rate}%`, icon: "FlaskConical" },
    { label: "컴플라이언스", value: `${qd.compliance_rate}%`, icon: "Shield" },
    { label: "품질 게이트", value: qd.quality_score >= 80 ? "통과" : "실패", icon: "ShieldCheck" },
    { label: "드리프트 점수", value: String(qd.defect_rate), icon: "TrendingUp" },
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

  const categoryDonut = catData.categories.map((c) => ({
    name: c.name,
    value: c.spec_count,
    color: `var(--brand-primary)`,
  }));

  return (
    <div data-testid="view-root" data-view="quality" className="p-6 space-y-4">
      <h1
        className="text-2xl font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        품질 및 컴플라이언스
      </h1>

      {/* QuickStats 6종 — API-backed */}
      <section aria-label="빠른 통계">
        <div className="grid grid-cols-2 md:grid-cols-6 gap-3">
          {quickStats.map((stat) => (
            <KpiCard
              key={stat.label}
              label={stat.label}
              value={stat.value}
              icon={stat.icon}
            />
          ))}
        </div>
      </section>

      <Tabs
        value={activeTab}
        onValueChange={(value) => {
          setSearchParams(value === "quality" ? {} : { tab: value });
        }}
      >
        <TabsList
          role="tablist"
          className="w-full justify-start"
          style={{ backgroundColor: "var(--bg-elevated)" }}
        >
          {TAB_ITEMS.map((tab) => (
            <TabsTrigger
              key={tab.id}
              value={tab.id}
              role="tab"
              className="flex items-center gap-1.5 text-xs"
            >
              <tab.icon className="w-3.5 h-3.5" />
              {tab.label}
            </TabsTrigger>
          ))}
        </TabsList>

        <TabsContent value="quality">
          <div className="space-y-4 mt-4">
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <DonutChart data={statusData} title="상태별" />
              <DonutChart data={priorityData} title="우선순위별" />
              <DonutChart data={categoryDonut} title="카테고리별" />
            </div>
            <DataTable columns={SPEC_COLUMNS} data={specTableData} searchable pageSize={5} />
          </div>
        </TabsContent>

        <TabsContent value="compliance">
          <div
            className="rounded-lg border p-6 mt-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <h2 className="text-lg font-semibold mb-2" style={{ color: "var(--text-primary)" }}>
              컴플라이언스
            </h2>
            <p className="text-sm" style={{ color: "var(--text-muted)" }}>
              컴플라이언스 검사 — K-인공지능기본법, OWASP, AI 기본법 패널.
            </p>
          </div>
        </TabsContent>

        <TabsContent value="security">
          <div
            className="rounded-lg border p-6 mt-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <h2 className="text-lg font-semibold mb-2" style={{ color: "var(--text-primary)" }}>
              보안 리스크
            </h2>
            <dl className="grid grid-cols-1 md:grid-cols-3 gap-3 text-sm">
              <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                <dt style={{ color: "var(--text-muted)" }}>결함률</dt>
                <dd className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>{qd.defect_rate}</dd>
              </div>
              <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                <dt style={{ color: "var(--text-muted)" }}>위반 항목</dt>
                <dd className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
                  {catData.categories.reduce((sum, category) => sum + category.violation_count, 0)}
                </dd>
              </div>
              <div className="rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                <dt style={{ color: "var(--text-muted)" }}>품질 점수</dt>
                <dd className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>{qd.quality_score}%</dd>
              </div>
            </dl>
          </div>
        </TabsContent>

        <TabsContent value="gap-analysis">
          <div className="mt-4">
            <HeatmapGrid data={heatmapData} title="갭 분석 히트맵" />
          </div>
        </TabsContent>

        <TabsContent value="impact">
          <div className="mt-4">
            <h3
              className="text-sm font-semibold mb-3"
              style={{ color: "var(--text-primary)" }}
            >
              의존성 그래프
            </h3>
            <div style={{ height: 300 }}>
              <ReactFlow nodes={DEP_NODES} edges={DEP_EDGES} fitView>
                <Background />
                <Controls />
              </ReactFlow>
            </div>
          </div>
        </TabsContent>

        <TabsContent value="sync-status">
          <div className="mt-4">
            <SyncStatusTree items={syncItems} title="동기화 상태" />
          </div>
        </TabsContent>
      </Tabs>
    </div>
  );
}
