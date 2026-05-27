import { useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { MermaidDiagram } from "@/components/common/MermaidDiagram";
import { useImpact } from "@/hooks/useImpact";
import { useSpecs } from "@/hooks/useSpecs";

export function ImpactPanel() {
  const [searchParams] = useSearchParams();
  const querySpecId = searchParams.get("spec");
  const [userPicked, setUserPicked] = useState<string | null>(null);
  const { data: specsData, isLoading: specsLoading } = useSpecs();
  const specs = specsData?.specs ?? [];
  const querySpecExists = querySpecId ? specs.some((spec) => spec.id === querySpecId) : false;
  const selectedSpecId = userPicked ?? (querySpecExists ? querySpecId : undefined) ?? specs[0]?.id ?? "";
  const { data: impact, isLoading: impactLoading } = useImpact(selectedSpecId);

  if (specsLoading) {
    return <div className="mt-4 p-6 text-sm" style={{ color: "var(--text-muted)" }}>로딩 중...</div>;
  }

  if (specs.length === 0) {
    return (
      <section className="mt-4 rounded-lg border p-8 text-center" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>분석할 스펙이 없습니다</p>
        <Link to="/specs" className="mt-2 inline-block text-xs underline" style={{ color: "var(--brand-primary)" }}>스펙 목록 →</Link>
      </section>
    );
  }

  return (
    <section data-testid="impact-panel" className="mt-4 space-y-4">
      <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
        <label className="text-xs font-medium" htmlFor="impact-spec-select" style={{ color: "var(--text-muted)" }}>스펙</label>
        <select
          id="impact-spec-select"
          className="mt-2 w-full rounded-md border px-3 py-2 text-sm"
          value={selectedSpecId}
          onChange={(event) => setUserPicked(event.target.value)}
          style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
        >
          {specs.map((spec) => <option key={spec.id} value={spec.id}>{spec.title}</option>)}
        </select>
      </div>

      {impactLoading && !impact && <div className="p-6 text-sm" style={{ color: "var(--text-muted)" }}>영향 분석 로딩 중...</div>}

      {!impactLoading && !impact && (
        <div className="rounded-lg border p-8 text-center" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <p className="text-sm" style={{ color: "var(--text-muted)" }}>영향 분석 데이터 없음</p>
        </div>
      )}

      {impact && (
        <>
          <div className="overflow-hidden rounded-lg border" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b text-left" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}>
                  <th className="px-4 py-2 font-medium" style={{ color: "var(--text-muted)" }}>파일</th>
                  <th className="px-4 py-2 font-medium" style={{ color: "var(--text-muted)" }}>변경</th>
                  <th className="px-4 py-2 font-medium" style={{ color: "var(--text-muted)" }}>라인</th>
                </tr>
              </thead>
              <tbody>
                {impact.affected_files.map((file) => (
                  <tr key={`${file.path}-${file.change_type}`} className="border-b" style={{ borderColor: "var(--border-default)" }}>
                    <td className="px-4 py-2 font-mono text-xs" style={{ color: "var(--text-primary)" }}>{file.path}</td>
                    <td className="px-4 py-2 text-xs" style={{ color: "var(--text-muted)" }}>{file.change_type}</td>
                    <td className="px-4 py-2 text-xs" style={{ color: "var(--text-muted)" }}>{file.lines_changed}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
            <h3 className="mb-3 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>Dependencies</h3>
            {impact.dependencies.length > 0 ? (
              <ul className="space-y-2 text-sm" style={{ color: "var(--text-muted)" }}>
                {impact.dependencies.map((dep, index) => (
                  <li key={`${dep.from}-${dep.to}-${index}`}>
                    <span className="font-mono" style={{ color: "var(--text-primary)" }}>{dep.from}</span>
                    {" → "}
                    <span className="font-mono" style={{ color: "var(--text-primary)" }}>{dep.to}</span>
                    {" "}
                    <span className="text-xs">({dep.type})</span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="text-sm" style={{ color: "var(--text-muted)" }}>Dependencies 없음</p>
            )}
          </div>

          <div className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)" }}>
            <h3 className="mb-3 text-sm font-semibold" style={{ color: "var(--text-primary)" }}>의존성 다이어그램</h3>
            {impact.mermaid_diagram?.trim() ? (
              <MermaidDiagram chart={impact.mermaid_diagram} />
            ) : (
              <p className="text-sm" style={{ color: "var(--text-muted)" }}>의존성 다이어그램 미생성</p>
            )}
          </div>

          <div className="rounded-lg border p-4 text-xs" style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--bg-inset)", color: "var(--text-muted)" }}>
            변경 전 의존성 검토 권장
          </div>
        </>
      )}
    </section>
  );
}
