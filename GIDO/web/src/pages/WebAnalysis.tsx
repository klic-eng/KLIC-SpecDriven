import { useState, type ComponentType } from "react";
import { useNavigate } from "react-router-dom";
import { DesignSystemPanel } from "@/components/web-analysis/panels/DesignSystemPanel";
import { IaPanel } from "@/components/web-analysis/panels/IaPanel";
import { IssuesPanel } from "@/components/web-analysis/panels/IssuesPanel";
import { OverviewPanel } from "@/components/web-analysis/panels/OverviewPanel";
import { PrototypesPanel } from "@/components/web-analysis/panels/PrototypesPanel";
import { ReportPanel } from "@/components/web-analysis/panels/ReportPanel";
import { ResponsivePanel } from "@/components/web-analysis/panels/ResponsivePanel";
import { ScreensPanel } from "@/components/web-analysis/panels/ScreensPanel";
import { UsabilityPanel } from "@/components/web-analysis/panels/UsabilityPanel";
import { WcagPanel } from "@/components/web-analysis/panels/WcagPanel";
import { useStartWebAnalysis, useWebAnalysisStatus } from "@/hooks/useWebAnalysis";

interface TabDefinition {
  label: string;
  Panel: ComponentType;
}

const TABS: TabDefinition[] = [
  { label: "개요", Panel: OverviewPanel },
  { label: "정보 구조(IA)", Panel: IaPanel },
  { label: "화면 목록", Panel: ScreensPanel },
  { label: "WCAG 2.2", Panel: WcagPanel },
  { label: "디자인 시스템", Panel: DesignSystemPanel },
  { label: "사용성 평가", Panel: UsabilityPanel },
  { label: "접근성 이슈", Panel: IssuesPanel },
  { label: "반응형", Panel: ResponsivePanel },
  { label: "프로토타입", Panel: PrototypesPanel },
  { label: "리포트", Panel: ReportPanel },
];

export default function WebAnalysis() {
  const navigate = useNavigate();
  const [activeTab, setActiveTab] = useState(0);
  const [analysisSpecId, setAnalysisSpecId] = useState("");
  const [analysisMessage, setAnalysisMessage] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const { data: status } = useWebAnalysisStatus();
  const startAnalysis = useStartWebAnalysis();
  const ActivePanel = TABS[activeTab].Panel;
  const selectedSpecId = status?.selected_spec?.trim() ?? "";

  async function handleStartAnalysis() {
    const specId = selectedSpecId || analysisSpecId.trim();
    if (!specId) {
      setAnalysisMessage({ tone: "error", text: "웹 분석을 시작할 스펙 ID를 입력하세요." });
      return;
    }

    try {
      const result = await startAnalysis.mutateAsync(specId);
      setAnalysisMessage({ tone: "success", text: `웹 분석이 시작되었습니다. ID: ${result.analysis_id} / 상태: ${result.status}` });
    } catch (error) {
      const message = error instanceof Error ? error.message : "알 수 없는 오류";
      setAnalysisMessage({ tone: "error", text: `웹 분석 시작에 실패했습니다. ${message}` });
    }
  }

  return (
    <div data-testid="view-root" data-view="web-analysis" className="p-6 space-y-5 overflow-y-auto">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>웹 분석 (Web Analysis)</h1>
          <p className="text-sm mt-1" style={{ color: "var(--text-muted)" }}>스펙 기반으로 정보 구조, 화면, 접근성, 디자인 시스템, 사용성을 분석합니다.</p>
        </div>
        <div className="flex flex-wrap justify-end gap-2">
          <button
            type="button"
            disabled
            className="px-3 py-2 rounded border text-xs disabled:cursor-not-allowed disabled:opacity-50"
            style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}
          >
            분석 히스토리
          </button>
          <button
            type="button"
            disabled
            className="px-3 py-2 rounded border text-xs disabled:cursor-not-allowed disabled:opacity-50"
            style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}
          >
            분석 템플릿
          </button>
          <button
            type="button"
            onClick={() => navigate("/settings")}
            className="px-3 py-2 rounded border text-xs"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            자동 분석 설정
          </button>
          <button
            type="button"
            onClick={handleStartAnalysis}
            disabled={startAnalysis.isPending}
            className="px-3 py-2 rounded border text-xs font-semibold disabled:opacity-60"
            style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--brand-primary)", color: "var(--bg-base)" }}
          >
            {startAnalysis.isPending ? "시작 중" : "+ 새 웹 분석"}
          </button>
        </div>
      </div>

      {analysisMessage && (
        <div
          role={analysisMessage.tone === "error" ? "alert" : "status"}
          data-testid="web-analysis-message"
          className="rounded-lg border px-4 py-3 text-xs"
          style={{
            borderColor: analysisMessage.tone === "error" ? "var(--status-danger)" : "var(--status-success)",
            backgroundColor: `color-mix(in srgb, ${analysisMessage.tone === "error" ? "var(--status-danger)" : "var(--status-success)"} 10%, transparent)`,
            color: analysisMessage.tone === "error" ? "var(--status-danger)" : "var(--status-success)",
          }}
        >
          {analysisMessage.text}
        </div>
      )}

      <section className="rounded-lg border px-4 py-3 grid grid-cols-1 md:grid-cols-3 gap-3 text-xs" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)", color: "var(--text-secondary)" }}>
        <div>선택된 스펙: <strong style={{ color: "var(--text-primary)" }}>{selectedSpecId || "-"}</strong></div>
        <div>버전: <strong style={{ color: "var(--text-primary)" }}>{status?.version ?? "-"}</strong></div>
        <div>단계: <strong style={{ color: "var(--text-primary)" }}>{status?.stage ?? "-"}</strong></div>
      </section>

      {!selectedSpecId && (
        <section
          aria-label="웹 분석 스펙 선택"
          className="rounded-lg border px-4 py-3"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <label className="block text-xs font-medium" htmlFor="web-analysis-spec-id" style={{ color: "var(--text-muted)" }}>
            <span>스펙 ID</span>
            <input
              id="web-analysis-spec-id"
              aria-label="웹 분석 스펙 ID"
              value={analysisSpecId}
              onChange={(event) => setAnalysisSpecId(event.target.value)}
              placeholder="user-auth"
              className="mt-1 h-10 w-full max-w-md rounded-md border px-3 text-sm"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
            />
          </label>
        </section>
      )}

      <nav className="flex gap-2 overflow-x-auto" aria-label="Web analysis tabs">
        {TABS.map((tab, index) => (
          <button
            key={tab.label}
            type="button"
            onClick={() => setActiveTab(index)}
            aria-pressed={activeTab === index}
            className="px-3 py-2 rounded text-xs whitespace-nowrap transition-colors"
            style={{
              backgroundColor: activeTab === index ? "var(--brand-primary)" : "var(--bg-surface)",
              color: activeTab === index ? "var(--bg-base)" : "var(--text-primary)",
              border: "1px solid var(--border-default)",
            }}
          >
            {tab.label}
          </button>
        ))}
      </nav>

      <ActivePanel />
    </div>
  );
}
