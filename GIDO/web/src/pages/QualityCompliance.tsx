import { useSearchParams } from "react-router-dom";
import { GitCompare, Network, RefreshCw, Scale, Shield, ShieldCheck } from "lucide-react";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CompliancePanel } from "@/components/quality/panels/CompliancePanel";
import { GapAnalysisPanel } from "@/components/quality/panels/GapAnalysisPanel";
import { ImpactPanel } from "@/components/quality/panels/ImpactPanel";
import { QualityOverviewPanel } from "@/components/quality/panels/QualityOverviewPanel";
import { SecurityPanel } from "@/components/quality/panels/SecurityPanel";
import { SyncStatusPanel } from "@/components/quality/panels/SyncStatusPanel";
import { useQualityDashboard, useQualitySync } from "@/hooks/useQualityDashboard";
import { formatPercent } from "@/lib/number-format";

const TAB_ITEMS = [
  { id: "quality", label: "품질", icon: ShieldCheck },
  { id: "compliance", label: "컴플라이언스", icon: Scale },
  { id: "security", label: "보안", icon: Shield },
  { id: "gap-analysis", label: "갭 분석", icon: GitCompare },
  { id: "impact", label: "영향 분석", icon: Network },
  { id: "sync-status", label: "동기화", icon: RefreshCw },
] as const;

export default function QualityCompliance() {
  const [searchParams, setSearchParams] = useSearchParams();
  const requestedTab = searchParams.get("tab") ?? "quality";
  const activeTab = TAB_ITEMS.some((tab) => tab.id === requestedTab) ? requestedTab : "quality";
  const { data: qd, isFallback } = useQualityDashboard();
  const qualitySync = useQualitySync();
  const hasRequirements = !isFallback && qd.total_requirements > 0;

  const essentialKpis = [
    { label: "전체 요구사항", value: isFallback ? "--" : String(qd.total_requirements), icon: "FileText" },
    { label: "테스트 통과율", value: hasRequirements ? formatPercent(qd.pass_rate) : "--", icon: "FlaskConical" },
    { label: "컴플라이언스", value: isFallback ? "--" : formatPercent(qd.compliance_rate), icon: "Shield" },
    { label: "품질 게이트", value: hasRequirements ? qd.quality_score >= 80 ? "통과" : "실패" : "--", icon: "ShieldCheck" },
  ];

  return (
    <div data-testid="view-root" data-view="quality" className="space-y-4 p-6">
      <div className="flex items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
          품질 및 컴플라이언스
        </h1>
        <button
          type="button"
          onClick={() => qualitySync.mutate()}
          disabled={qualitySync.isPending}
          className="inline-flex items-center gap-1.5 rounded-md border px-3 py-2 text-xs font-medium disabled:opacity-60"
          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)", backgroundColor: "var(--bg-surface)" }}
        >
          <RefreshCw className={`h-3.5 w-3.5 ${qualitySync.isPending ? "animate-spin" : ""}`} />
          {qualitySync.isPending ? "동기화 중" : "Sync"}
        </button>
      </div>

      <section aria-label="전체 컨텍스트" className="grid grid-cols-2 gap-3 md:grid-cols-4">
        {essentialKpis.map((kpi) => (
          <KpiCard key={kpi.label} label={kpi.label} value={kpi.value} icon={kpi.icon} />
        ))}
      </section>

      <Tabs
        value={activeTab}
        onValueChange={(value) => {
          const next = new URLSearchParams(searchParams);
          if (value === "quality") {
            next.delete("tab");
          } else {
            next.set("tab", value);
          }
          setSearchParams(next);
        }}
      >
        <TabsList role="tablist" className="w-full justify-start" style={{ backgroundColor: "var(--bg-elevated)" }}>
          {TAB_ITEMS.map((tab) => (
            <TabsTrigger key={tab.id} value={tab.id} role="tab" className="flex items-center gap-1.5 text-xs">
              <tab.icon className="h-3.5 w-3.5" />
              {tab.label}
            </TabsTrigger>
          ))}
        </TabsList>

        <TabsContent value="quality"><QualityOverviewPanel /></TabsContent>
        <TabsContent value="compliance"><CompliancePanel /></TabsContent>
        <TabsContent value="security"><SecurityPanel /></TabsContent>
        <TabsContent value="gap-analysis"><GapAnalysisPanel /></TabsContent>
        <TabsContent value="impact"><ImpactPanel /></TabsContent>
        <TabsContent value="sync-status"><SyncStatusPanel /></TabsContent>
      </Tabs>
    </div>
  );
}
