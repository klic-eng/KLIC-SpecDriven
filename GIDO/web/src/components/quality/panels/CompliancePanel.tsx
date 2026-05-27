import { useMemo } from "react";
import { useCompliance } from "@/hooks/useCompliance";
import { formatDecimal } from "@/lib/number-format";

const STATUS_LABELS = {
  pass: "pass",
  warning: "warning",
  fail: "fail",
};

const STATUS_COLORS = {
  pass: "var(--status-success)",
  warning: "var(--status-warning)",
  fail: "var(--status-danger)",
};

export function CompliancePanel() {
  const { data: compliance, isLoading, isError } = useCompliance();

  const scoreTier = useMemo(() => {
    if (!compliance) return "danger";
    if (compliance.overall_score >= 80) return "good";
    if (compliance.overall_score >= 60) return "warning";
    return "danger";
  }, [compliance]);

  if (isLoading) {
    return <div className="mt-4 p-6 text-sm" style={{ color: "var(--text-muted)" }}>로딩 중...</div>;
  }

  if (isError) {
    return <ComplianceEmptyState>컴플라이언스 데이터를 가져올 수 없습니다</ComplianceEmptyState>;
  }

  if (!compliance) {
    return <ComplianceEmptyState>K-LAW 컴플라이언스 데이터가 없습니다 · 백엔드에서 자동 수집됩니다</ComplianceEmptyState>;
  }

  return (
    <section data-testid="compliance-panel" className="mt-4 space-y-4">
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-[220px_1fr]">
        <div className="rounded-lg border p-5" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
          <p className="text-xs font-medium" style={{ color: "var(--text-muted)" }}>종합 점수</p>
          <div
            data-testid="compliance-overall-score"
            data-tier={scoreTier}
            className="mt-2 text-5xl font-semibold tabular-nums"
            style={{ color: scoreTier === "good" ? "var(--status-success)" : scoreTier === "warning" ? "var(--status-warning)" : "var(--status-danger)" }}
          >
            {formatDecimal(compliance.overall_score)}
          </div>
        </div>

        <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
          <h3 className="mb-3 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>체크 리스트</h3>
          <div className="space-y-2">
            {compliance.checks.map((check) => (
              <div key={check.id} className="flex items-start justify-between gap-3 rounded border p-3" style={{ borderColor: "var(--border-default)" }}>
                <div>
                  <p className="text-sm font-medium" style={{ color: "var(--text-primary)" }}>{check.name}</p>
                  <p className="mt-1 text-xs" style={{ color: "var(--text-muted)" }}>{check.description}</p>
                </div>
                <span className="rounded px-2 py-0.5 text-[11px] font-semibold" style={{ color: STATUS_COLORS[check.status], backgroundColor: "var(--bg-inset)" }}>
                  {STATUS_LABELS[check.status]}
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>

      <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
        <h3 className="mb-3 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>PII Findings</h3>
        {compliance.pii_findings.length > 0 ? (
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left" style={{ borderColor: "var(--border-default)" }}>
                <th className="px-2 py-1 font-medium" style={{ color: "var(--text-muted)" }}>파일</th>
                <th className="px-2 py-1 font-medium" style={{ color: "var(--text-muted)" }}>라인</th>
                <th className="px-2 py-1 font-medium" style={{ color: "var(--text-muted)" }}>유형</th>
                <th className="px-2 py-1 font-medium" style={{ color: "var(--text-muted)" }}>심각도</th>
              </tr>
            </thead>
            <tbody>
              {compliance.pii_findings.map((finding, index) => (
                <tr key={`${finding.file}-${finding.line}-${index}`} className="border-b" style={{ borderColor: "var(--border-default)" }}>
                  <td className="px-2 py-1 font-mono text-xs" style={{ color: "var(--text-primary)" }}>{finding.file}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: "var(--text-muted)" }}>{finding.line}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: "var(--text-muted)" }}>{finding.type}</td>
                  <td className="px-2 py-1 text-xs font-semibold" style={{ color: STATUS_COLORS.warning }}>{finding.severity}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="text-sm" style={{ color: "var(--text-muted)" }}>PII findings 없음</p>
        )}
      </div>

      <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
        <h3 className="mb-2 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>딥페이크 리스크</h3>
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>
          level: <span className="font-semibold" style={{ color: "var(--text-primary)" }}>{compliance.deepfake_risk.level}</span>
          {" · "}score: {formatDecimal(compliance.deepfake_risk.score)}
        </p>
        {compliance.deepfake_risk.factors.length > 0 && (
          <ul className="mt-2 list-disc space-y-1 pl-5 text-xs" style={{ color: "var(--text-muted)" }}>
            {compliance.deepfake_risk.factors.map((factor) => <li key={factor}>{factor}</li>)}
          </ul>
        )}
      </div>

      <div className="rounded-lg border p-4 text-xs" style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--bg-inset)", color: "var(--text-muted)" }}>
        K-LAW_024 (PII 금지) · K-LAW_020 (딥페이크 표시)
      </div>
    </section>
  );
}

function ComplianceEmptyState({ children }: { children: React.ReactNode }) {
  return (
    <section className="mt-4 rounded-lg border p-8 text-center" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>{children}</p>
    </section>
  );
}
