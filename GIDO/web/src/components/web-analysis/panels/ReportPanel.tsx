import { KpiCard } from "@/components/dashboard/KpiCard";
import { useWebAnalysisStatus, useWebAnalysisUsability, useWebAnalysisWcag } from "@/hooks/useWebAnalysis";
import { formatDecimal, formatPercent } from "@/lib/number-format";
import { PanelCard, PanelState } from "./panelShared";

export function ReportPanel() {
  const status = useWebAnalysisStatus();
  const wcag = useWebAnalysisWcag();
  const usability = useWebAnalysisUsability();

  if (status.isLoading || wcag.isLoading || usability.isLoading) return <PanelState>리포트를 구성하는 중입니다.</PanelState>;
  if (!status.data || !wcag.data || !usability.data) return <PanelState>리포트 데이터를 가져올 수 없습니다.</PanelState>;

  const passRate = wcag.data.total > 0 ? (wcag.data.passed / wcag.data.total) * 100 : 0;
  const usabilityScores = Object.values(usability.data.scores);
  const usabilityAverage = usabilityScores.length ? usabilityScores.reduce((sum, value) => sum + value, 0) / usabilityScores.length : 0;

  return (
    <div className="space-y-4">
      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="분석 스펙" value={status.data.selected_spec} icon="FileText" />
        <KpiCard label="현재 단계" value={status.data.stage} icon="Activity" />
        <KpiCard label="WCAG 통과율" value={formatPercent(passRate)} icon="ShieldCheck" />
        <KpiCard label="사용성 평균" value={formatDecimal(usabilityAverage)} icon="TrendingUp" />
      </section>
      <PanelCard>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>요약 리포트</h2>
        <dl className="grid grid-cols-1 md:grid-cols-2 gap-3 text-sm">
          <div><dt style={{ color: "var(--text-muted)" }}>버전</dt><dd style={{ color: "var(--text-primary)" }}>{status.data.version}</dd></div>
          <div><dt style={{ color: "var(--text-muted)" }}>WCAG</dt><dd style={{ color: "var(--text-primary)" }}>{wcag.data.passed} 준수, {wcag.data.partial} 부분 준수, {wcag.data.failed} 미준수</dd></div>
          <div><dt style={{ color: "var(--text-muted)" }}>사용성 항목</dt><dd style={{ color: "var(--text-primary)" }}>{usabilityScores.length}개 휴리스틱</dd></div>
          <div><dt style={{ color: "var(--text-muted)" }}>권장 다음 단계</dt><dd style={{ color: "var(--text-primary)" }}>접근성 이슈 검토 후 FDE 프로토타입 생성</dd></div>
        </dl>
      </PanelCard>
    </div>
  );
}
