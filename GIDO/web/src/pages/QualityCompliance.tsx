import { useState } from "react";
import { Tabs, TabsList, TabsTrigger, TabsContent } from "@/components/ui/tabs";
import {
  ShieldCheck,
  Scale,
  BarChart3,
  GitBranch,
  RefreshCw,
} from "lucide-react";

/**
 * Quality & Compliance — 5개 탭 통합 뷰
 *
 * fulfills: G-SFR-IA-002 (Quality/Compliance/GapAnalysis/Impact/SyncStatus 흡수)
 */

const TAB_ITEMS = [
  { id: "quality", label: "Quality", icon: ShieldCheck },
  { id: "compliance", label: "Compliance", icon: Scale },
  { id: "gap-analysis", label: "Gap Analysis", icon: BarChart3 },
  { id: "impact", label: "Impact", icon: GitBranch },
  { id: "sync-status", label: "Sync Status", icon: RefreshCw },
] as const;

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

      <Tabs value={activeTab} onValueChange={setActiveTab}>
        <TabsList
          role="tablist"
          className="w-full justify-start"
          style={{
            backgroundColor: "var(--bg-elevated)",
          }}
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

        {TAB_ITEMS.map((tab, i) => (
          <TabsContent key={tab.id} value={tab.id}>
            <div
              data-testid={`${tab.id}-tab-panel`}
              data-tab={tab.id}
              data-active={activeTab === tab.id ? "true" : "false"}
              className="rounded-lg border p-6"
              style={{
                backgroundColor: "var(--bg-surface)",
                borderColor: "var(--border-default)",
              }}
            >
              <h2
                className="text-lg font-semibold mb-2"
                style={{ color: "var(--text-primary)" }}
              >
                {tab.label}
              </h2>
              <p
                className="text-sm"
                style={{ color: "var(--text-muted)" }}
              >
                {tab.label} panel — content area ({TAB_ITEMS[i].id}).
              </p>
            </div>
          </TabsContent>
        ))}
      </Tabs>
    </div>
  );
}
