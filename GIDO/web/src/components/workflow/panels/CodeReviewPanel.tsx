import { useSpecs } from "@/hooks/useSpecs";
import type { WorkflowStagePanelProps } from "../WorkflowPanelSlot";
import { EmptyState, KpiGrid, PanelShell, QualityBar, avgQuality, priorityLabel } from "./panelUtils";

export function CodeReviewPanel({ onTrigger }: WorkflowStagePanelProps) {
  const { data } = useSpecs({ status: "review" });
  const specs = data?.specs ?? [];
  const openTasks = specs.reduce((sum, spec) => sum + Math.max(spec.requirements.total - Math.round(spec.requirements.total * spec.quality_score / 100), 0), 0);

  return (
    <PanelShell
      testId="code-review-panel"
      title="Code Review"
      description="리뷰 대기 스펙을 승인하거나 변경 요청으로 되돌립니다."
    >
      <KpiGrid
        items={[
          { label: "리뷰 대기", value: String(specs.length), icon: "FileText" },
          { label: "평균 품질", value: `${avgQuality(specs)}점`, icon: "ShieldCheck" },
          { label: "오픈 태스크", value: String(openTasks), icon: "ListChecks" },
          { label: "평균 소요", value: "--", icon: "Clock" },
        ]}
      />

      <GuidanceCard text="EARS 표기법 준수 · RFC 2119 키워드 확인" />

      {specs.length === 0 ? (
        <EmptyState message="검토할 스펙이 없습니다." />
      ) : (
        <div className="overflow-x-auto rounded-lg border" style={{ borderColor: "var(--border-default)" }}>
          <table className="w-full text-sm">
            <thead style={{ color: "var(--text-muted)", backgroundColor: "var(--bg-inset)" }}>
              <tr>
                <th className="px-3 py-2 text-left">스펙 ID</th>
                <th className="px-3 py-2 text-left">품질</th>
                <th className="px-3 py-2 text-left">태그</th>
                <th className="px-3 py-2 text-left">우선순위</th>
                <th className="px-3 py-2 text-right">액션</th>
              </tr>
            </thead>
            <tbody>
              {specs.map((spec) => (
                <tr key={spec.id} className="border-t" style={{ borderColor: "var(--border-default)" }}>
                  <td className="px-3 py-2 font-medium" style={{ color: "var(--text-primary)" }}>{spec.id}</td>
                  <td className="px-3 py-2"><QualityBar value={spec.quality_score} /></td>
                  <td className="px-3 py-2" style={{ color: "var(--text-secondary)" }}>{spec.tags.join(", ") || "-"}</td>
                  <td className="px-3 py-2" style={{ color: "var(--text-secondary)" }}>{priorityLabel(spec.priority)}</td>
                  <td className="px-3 py-2">
                    <div className="flex justify-end gap-2">
                      <button
                        type="button"
                        className="rounded border px-3 py-1 text-xs font-medium"
                        style={{ borderColor: "var(--border-default)", color: "var(--status-success)" }}
                        onClick={() => onTrigger("approve", spec.id)}
                      >
                        승인
                      </button>
                      <button
                        type="button"
                        className="rounded border px-3 py-1 text-xs"
                        style={{ borderColor: "var(--border-default)", color: "var(--status-warning)" }}
                        onClick={() => onTrigger("request-changes", spec.id)}
                      >
                        변경 요청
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
