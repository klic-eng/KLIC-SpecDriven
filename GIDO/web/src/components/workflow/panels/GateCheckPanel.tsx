import { useNavigate } from "react-router-dom";
import { useSpecs } from "@/hooks/useSpecs";
import { formatPercent, formatScore } from "@/lib/number-format";
import { KpiGrid, PanelShell, QualityBar } from "./panelUtils";

const GATES = ["K-TDD-001", "K-SEC-001", "K-LAW_024", "TRUST5 ≥ 80"] as const;

export function GateCheckPanel() {
  const navigate = useNavigate();
  const { data } = useSpecs({ status: "implemented" });
  const implemented = data?.specs ?? [];
  const specs = implemented.filter((spec) => spec.quality_score < 80);
  const avg = specs.length === 0 ? 100 : specs.reduce((sum, spec) => sum + spec.quality_score, 0) / specs.length;
  const passRate = implemented.length === 0 ? 100 : ((implemented.length - specs.length) / implemented.length) * 100;

  return (
    <PanelShell
      testId="gate-check-panel"
      title="Gate Check"
      description="품질 80점 미만 스펙을 릴리즈 전 게이트에서 차단합니다."
    >
      <KpiGrid
        items={[
          { label: "게이트 대기", value: String(specs.length), icon: "FileText" },
          { label: "평균 품질", value: formatScore(avg), icon: "ShieldCheck" },
          { label: "통과율", value: formatPercent(passRate), icon: "CheckCircle" },
          { label: "미통과", value: String(specs.length), icon: "AlertTriangle" },
        ]}
      />

      <div className="grid gap-3 md:grid-cols-4">
        {GATES.map((gate) => (
          <div key={gate} className="rounded-lg border p-3" style={{ borderColor: "var(--border-default)" }}>
            <div className="text-sm font-medium" style={{ color: "var(--text-primary)" }}>{gate}</div>
            <span
              className="mt-2 inline-flex rounded px-2 py-0.5 text-xs font-semibold"
              style={{
                color: specs.length === 0 ? "var(--status-success)" : "var(--status-danger)",
                backgroundColor: "var(--bg-inset)",
              }}
            >
              {specs.length === 0 ? "PASS" : "FAIL"}
            </span>
          </div>
        ))}
      </div>

      <GuidanceCard text="품질 80점 미만 → 머지 불가 (K-TDD-002)" />

      {specs.length === 0 ? (
        <div className="rounded-lg border p-6 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--status-success)" }}>
          모든 스펙이 품질 게이트를 통과했습니다 ✓
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border" style={{ borderColor: "var(--border-default)" }}>
          <table className="w-full text-sm">
            <thead style={{ color: "var(--text-muted)", backgroundColor: "var(--bg-inset)" }}>
              <tr>
                <th className="px-3 py-2 text-left">스펙 ID</th>
                <th className="px-3 py-2 text-left">TRUST5</th>
                <th className="px-3 py-2 text-left">위반 수</th>
                <th className="px-3 py-2 text-right">액션</th>
              </tr>
            </thead>
            <tbody>
              {specs.map((spec) => {
                const violations = Math.max(1, Math.ceil((80 - spec.quality_score) / 10));
                return (
                  <tr key={spec.id} className="border-t" style={{ borderColor: "var(--border-default)" }}>
                    <td className="px-3 py-2 font-medium" style={{ color: "var(--text-primary)" }}>{spec.id}</td>
                    <td className="px-3 py-2"><QualityBar value={spec.quality_score} /></td>
                    <td className="px-3 py-2" style={{ color: "var(--status-danger)" }}>{violations}</td>
                    <td className="px-3 py-2">
                      <div className="flex justify-end gap-2">
                        <button
                          type="button"
                          className="rounded border px-3 py-1 text-xs font-medium"
                          style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                          onClick={() => navigate(`/specs/${spec.id}`)}
                        >
                          상세 보기
                        </button>
                        <button
                          type="button"
                          className="rounded border px-3 py-1 text-xs"
                          style={{ borderColor: "var(--border-default)", color: "var(--status-warning)" }}
                          onClick={() => navigate(`/specs/${spec.id}`)}
                        >
                          재작업
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </PanelShell>
  );
}

function GuidanceCard({ text }: { text: string }) {
  return (
    <div className="rounded-lg border p-4 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--text-secondary)" }}>
      {text}
    </div>
  );
}
