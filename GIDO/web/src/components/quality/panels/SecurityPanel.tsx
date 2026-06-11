import { Link } from "react-router-dom";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { useCompliance } from "@/hooks/useCompliance";
import { useQualityByCategory } from "@/hooks/useQualityByCategory";
import { useQualityDashboard } from "@/hooks/useQualityDashboard";
import { formatDecimal, formatPercent } from "@/lib/number-format";

const SEVERITY_COLOR: Record<string, string> = {
  high: "var(--status-danger)",
  medium: "var(--status-warning)",
  low: "var(--text-muted)",
};

export function SecurityPanel() {
  const { data: qd } = useQualityDashboard();
  const { data: catData } = useQualityByCategory();
  const { data: compliance } = useCompliance();
  const hasRequirements = (qd.total_requirements ?? 0) > 0;

  const violationCount = catData.categories.reduce((sum, category) => sum + category.violation_count, 0);
  const piiFindings = compliance?.pii_findings ?? [];
  const topFindings = piiFindings.slice(0, 5);
  const noIssues = violationCount === 0 && piiFindings.length === 0;

  if (noIssues) {
    return (
      <section
        data-testid="security-panel"
        className="mt-4 rounded-lg border p-8 text-center"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
      >
        <p className="text-sm" style={{ color: "var(--status-success)" }}>보안 이슈가 없습니다 ✓</p>
      </section>
    );
  }

  return (
    <section data-testid="security-panel" className="mt-4 space-y-4">
      <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
        <KpiCard label="결함률" value={hasRequirements ? formatDecimal(qd.defect_rate) : "--"} icon="AlertTriangle" />
        <KpiCard label="위반 항목" value={String(violationCount)} icon="ShieldAlert" />
        <KpiCard label="품질 점수" value={hasRequirements ? formatPercent(qd.quality_score) : "--"} icon="ShieldCheck" />
      </div>

      {piiFindings.length > 0 && (
        <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
          <div className="mb-3 flex items-center justify-between">
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>PII 발견 항목 (상위 5개)</h3>
            <Link to="/quality?tab=compliance" className="text-xs underline" style={{ color: "var(--brand-primary)" }}>
              전체 보기 →
            </Link>
          </div>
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
              {topFindings.map((finding, index) => (
                <tr key={`${finding.file}-${finding.line}-${index}`} className="border-b" style={{ borderColor: "var(--border-default)" }}>
                  <td className="px-2 py-1 font-mono text-xs" style={{ color: "var(--text-primary)" }}>{finding.file}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: "var(--text-muted)" }}>{finding.line}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: "var(--text-muted)" }}>{finding.type}</td>
                  <td className="px-2 py-1 text-xs font-semibold" style={{ color: SEVERITY_COLOR[finding.severity] }}>{finding.severity}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="rounded-lg border p-4 text-xs" style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--bg-inset)", color: "var(--text-muted)" }}>
        OWASP Top 10 검토 · K-SEC-001 시크릿 금지
      </div>
    </section>
  );
}
