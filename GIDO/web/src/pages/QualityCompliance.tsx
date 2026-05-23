import { useState } from "react";
import { Tabs, TabsList, TabsTrigger, TabsContent } from "@/components/ui/tabs";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { DonutChart } from "@/components/charts/DonutChart";
import { DataTable } from "@/components/data-table/DataTable";
import { HeatmapGrid } from "@/components/charts/HeatmapGrid";
import { SyncStatusTree } from "@/components/charts/SyncStatusTree";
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
  { id: "quality", label: "Quality", icon: ShieldCheck },
  { id: "compliance", label: "Compliance", icon: Scale },
  { id: "gap-analysis", label: "Gap Analysis", icon: BarChart3 },
  { id: "impact", label: "Impact", icon: GitBranch },
  { id: "sync-status", label: "Sync Status", icon: RefreshCw },
] as const;

const QUICK_STATS = [
  { label: "Total Requirements", value: "248", delta: "+12", icon: "FileText" },
  { label: "Covered", value: "214", delta: "+18", icon: "CheckCircle" },
  { label: "Test Pass Rate", value: "94.2%", delta: "+1.3%", icon: "FlaskConical" },
  { label: "Compliance", value: "97%", delta: "+0.5%", icon: "Shield" },
  { label: "Quality Gate", value: "PASS", icon: "ShieldCheck" },
  { label: "Drift Score", value: "3", delta: "-2", icon: "TrendingUp" },
];

const STATUS_DATA = [
  { name: "Active", value: 18, color: "var(--status-success)" },
  { name: "Review", value: 8, color: "var(--status-warning)" },
  { name: "Draft", value: 12, color: "var(--status-info)" },
  { name: "Closed", value: 5, color: "var(--text-muted)" },
];

const PRIORITY_DATA = [
  { name: "MVP", value: 10, color: "var(--gido-green)" },
  { name: "Core", value: 15, color: "var(--gido-blue)" },
  { name: "Product", value: 12, color: "var(--gido-yellow)" },
  { name: "RFP", value: 3, color: "var(--gido-red)" },
];

const CATEGORY_DATA = [
  { name: "Functional", value: 20, color: "var(--brand-primary)" },
  { name: "Non-Functional", value: 10, color: "var(--brand-accent)" },
  { name: "Security", value: 8, color: "var(--status-danger)" },
  { name: "Performance", value: 6, color: "var(--gido-purple)" },
];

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
  { key: "name", label: "Name", sortable: true },
  { key: "category", label: "Category", sortable: true },
  { key: "status", label: "Status" },
  { key: "coverage", label: "Coverage", sortable: true },
  { key: "updated", label: "Updated", sortable: true },
];

const SPEC_DATA: SpecRow[] = [
  { id: "REQ-001", name: "User Authentication", category: "Functional", status: "active", coverage: 92, updated: "2h ago" },
  { id: "REQ-002", name: "Data Encryption", category: "Security", status: "active", coverage: 100, updated: "1d ago" },
  { id: "REQ-003", name: "API Rate Limiting", category: "Performance", status: "review", coverage: 78, updated: "4h ago" },
  { id: "REQ-004", name: "Audit Logging", category: "Non-Functional", status: "draft", coverage: 45, updated: "2d ago" },
  { id: "REQ-005", name: "Payment Processing", category: "Functional", status: "active", coverage: 88, updated: "6h ago" },
  { id: "REQ-006", name: "Error Handling", category: "Non-Functional", status: "closed", coverage: 100, updated: "3d ago" },
  { id: "REQ-007", name: "Session Management", category: "Security", status: "active", coverage: 95, updated: "1h ago" },
  { id: "REQ-008", name: "Search Functionality", category: "Functional", status: "review", coverage: 60, updated: "8h ago" },
];

const HEATMAP_DATA = [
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

const SYNC_ITEMS = [
  { id: "spec", label: "Specs", status: "synced" as const, children: [
    { id: "requirements", label: "Requirements", status: "synced" as const },
    { id: "acceptance", label: "Acceptance", status: "pending" as const },
  ]},
  { id: "code", label: "Code", status: "synced" as const, children: [
    { id: "tests", label: "Tests", status: "error" as const },
    { id: "coverage", label: "Coverage", status: "synced" as const },
  ]},
  { id: "quality", label: "Quality", status: "synced" as const, children: [
    { id: "gates", label: "Gates", status: "synced" as const },
  ]},
];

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
  const [activeTab, setActiveTab] = useState("quality");

  return (
    <div data-testid="view-root" data-view="quality" className="p-6 space-y-4">
      <h1
        className="text-2xl font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        Quality & Compliance
      </h1>

      {/* QuickStats 6종 */}
      <section aria-label="Quick Stats">
        <div className="grid grid-cols-2 md:grid-cols-6 gap-3">
          {QUICK_STATS.map((stat) => (
            <KpiCard
              key={stat.label}
              label={stat.label}
              value={stat.value}
              delta={stat.delta}
              icon={stat.icon}
            />
          ))}
        </div>
      </section>

      <Tabs value={activeTab} onValueChange={setActiveTab}>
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
              <DonutChart data={STATUS_DATA} title="By Status" />
              <DonutChart data={PRIORITY_DATA} title="By Priority" />
              <DonutChart data={CATEGORY_DATA} title="By Category" />
            </div>
            <DataTable columns={SPEC_COLUMNS} data={SPEC_DATA} searchable pageSize={5} />
          </div>
        </TabsContent>

        <TabsContent value="compliance">
          <div
            className="rounded-lg border p-6 mt-4"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
          >
            <h2 className="text-lg font-semibold mb-2" style={{ color: "var(--text-primary)" }}>
              Compliance
            </h2>
            <p className="text-sm" style={{ color: "var(--text-muted)" }}>
              Compliance checks — K-LAW, OWASP, AI Basic Law panel.
            </p>
          </div>
        </TabsContent>

        <TabsContent value="gap-analysis">
          <div className="mt-4">
            <HeatmapGrid data={HEATMAP_DATA} title="Gap Analysis Heatmap" />
          </div>
        </TabsContent>

        <TabsContent value="impact">
          <div className="mt-4">
            <h3
              className="text-sm font-semibold mb-3"
              style={{ color: "var(--text-primary)" }}
            >
              Dependency Graph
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
            <SyncStatusTree items={SYNC_ITEMS} title="Sync Status" />
          </div>
        </TabsContent>
      </Tabs>
    </div>
  );
}
