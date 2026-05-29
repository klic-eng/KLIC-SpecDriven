import { useNavigate } from "react-router-dom";
import { useSpecs } from "@/hooks/useSpecs";
import type { WorkflowStagePanelProps } from "../WorkflowPanelSlot";
import { EmptyState, KpiGrid, PanelShell, priorityLabel, specComplexity } from "./panelUtils";

export function CodeCreatePanel({ onTrigger }: WorkflowStagePanelProps) {
  const navigate = useNavigate();
  const { data } = useSpecs({ status: "approved" });
  const specs = data?.specs ?? [];
  const completion = specs.length === 0 ? 100 : 0;

  return (
    <PanelShell
      testId="code-create-panel"
      title="Code Create"
      description="승인된 스펙을 구현 작업 큐로 연결합니다."
    >
      <KpiGrid
        items={[
          { label: "대기 스펙", value: String(specs.length), icon: "FileText" },
          { label: "평균 복잡도", value: specComplexity(specs), icon: "ListChecks" },
          { label: "예상 소요", value: `${Math.max(specs.length * 4, 0)}h`, icon: "Clock" },
          { label: "완료율", value: `${completion}%`, icon: "ShieldCheck" },
        ]}
      />

      <GuidanceCard text="TDD 먼저: K-TDD-001 · 테스트 없이 머지 금지" />

      {specs.length === 0 ? (
        <EmptyState message="구현 대기 스펙이 없습니다." />
      ) : (
        <div className="overflow-x-auto rounded-lg border" style={{ borderColor: "var(--border-default)" }}>
          <table className="w-full text-sm">
            <thead style={{ color: "var(--text-muted)", backgroundColor: "var(--bg-inset)" }}>
              <tr>
                <th className="px-3 py-2 text-left">스펙 ID</th>
                <th className="px-3 py-2 text-left">티어</th>
                <th className="px-3 py-2 text-left">요구사항</th>
                <th className="px-3 py-2 text-left">우선순위</th>
                <th className="px-3 py-2 text-right">액션</th>
              </tr>
            </thead>
            <tbody>
              {specs.map((spec) => (
                <tr key={spec.id} className="border-t" style={{ borderColor: "var(--border-default)" }}>
                  <td className="px-3 py-2 font-medium" style={{ color: "var(--text-primary)" }}>{spec.id}</td>
                  <td className="px-3 py-2" style={{ color: "var(--text-secondary)" }}>{spec.tier.toUpperCase()}</td>
                  <td className="px-3 py-2" style={{ color: "var(--text-secondary)" }}>{spec.requirements.total}</td>
                  <td className="px-3 py-2" style={{ color: "var(--text-secondary)" }}>{priorityLabel(spec.priority)}</td>
                  <td className="px-3 py-2">
                    <div className="flex justify-end gap-2">
                      <button
                        type="button"
                        className="rounded border px-3 py-1 text-xs font-medium"
                        style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                        onClick={() => onTrigger("start-impl", spec.id)}
                      >
                        구현 시작
                      </button>
                      <button
                        type="button"
                        className="rounded border px-3 py-1 text-xs"
                        style={{ borderColor: "var(--border-default)", color: "var(--text-muted)" }}
                        onClick={() => navigate(`/specs/${spec.id}`)}
                      >
                        스펙 보기
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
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
