import { Link } from "react-router-dom";
import { PanelCard } from "./panelShared";

export function PrototypesPanel() {
  return (
    <PanelCard>
      <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
        <div>
          <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>프로토타입</h2>
          <p className="text-xs mt-1" style={{ color: "var(--text-muted)" }}>분석 결과를 기반으로 FDE 엔진에서 화면 프로토타입을 생성합니다.</p>
        </div>
        <Link
          to="/engines/fde"
          className="inline-flex items-center justify-center rounded border px-3 py-2 text-xs font-semibold"
          style={{ borderColor: "var(--brand-primary)", backgroundColor: "var(--brand-primary)", color: "var(--bg-base)" }}
        >
          FDE로 이동
        </Link>
      </div>
    </PanelCard>
  );
}
