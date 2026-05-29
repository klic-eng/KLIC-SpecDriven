import { KpiCard } from "@/components/dashboard/KpiCard";
import { useWebAnalysisIa } from "@/hooks/useWebAnalysis";
import type { WebAnalysisIaNode } from "@/types/web-analysis";
import { PanelCard, PanelState } from "./panelShared";

function TreeNode({ node, depth = 0 }: { node: WebAnalysisIaNode; depth?: number }) {
  return (
    <li>
      <div className="rounded border px-3 py-2 text-sm" style={{ borderColor: "var(--border-default)", color: "var(--text-primary)", marginLeft: depth * 16 }}>
        {node.name}
      </div>
      {node.children && (
        <ul className="mt-2 space-y-2">
          {node.children.map((child) => <TreeNode key={`${node.name}-${child.name}`} node={child} depth={depth + 1} />)}
        </ul>
      )}
    </li>
  );
}

export function IaPanel() {
  const { data, isLoading, isError } = useWebAnalysisIa();

  if (isLoading) return <PanelState>정보 구조 데이터를 불러오는 중입니다.</PanelState>;
  if (isError || !data) return <PanelState>정보 구조 데이터를 가져올 수 없습니다.</PanelState>;

  return (
    <div className="space-y-4">
      <section className="grid grid-cols-1 md:grid-cols-3 gap-3">
        <KpiCard label="페이지 수" value={`${data.page_count}`} icon="FileText" />
        <KpiCard label="IA 깊이" value={`${data.depth}`} icon="Link2" />
        <KpiCard label="루트" value={data.tree.name} icon="FolderKanban" />
      </section>
      <PanelCard>
        <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>사이트맵 트리</h2>
        <ul className="space-y-2">
          <TreeNode node={data.tree} />
        </ul>
      </PanelCard>
    </div>
  );
}
