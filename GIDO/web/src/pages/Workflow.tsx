import { useParams, Link } from "react-router-dom";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { WORKFLOW_STAGES, getActiveStage } from "@/hooks/useWorkflow";
import {
  Lightbulb,
  FileText,
  CheckCircle,
  Code,
  BarChart3,
  GitPullRequest,
  ShieldCheck,
  Lock,
  Rocket,
} from "lucide-react";

/**
 * Workflow — 9단계 통합 뷰
 *
 * fulfills: G-SFR-IA-002 (SpecList/SpecDetail/Validation/AutoFix/HadaReview/Diff 흡수)
 * /workflow       → 전체 9단계 띠 + 요약
 * /workflow/:stage → 해당 스테이지 상세 패널
 */

const ICON_MAP: Record<string, React.ComponentType<{ className?: string; style?: React.CSSProperties }>> = {
  Lightbulb,
  FileText,
  CheckCircle,
  Code,
  BarChart3,
  GitPullRequest,
  ShieldCheck,
  Lock,
  Rocket,
};

export default function Workflow() {
  const { stage } = useParams<{ stage?: string }>();

  return (
    <div data-testid="view-root" data-view="workflow" className="p-6 space-y-6">
      <WorkflowStrip activeStageId={stage} />

      {stage ? (
        <StagePanel stageId={stage} />
      ) : (
        <WorkflowOverview />
      )}
    </div>
  );
}

function StagePanel({ stageId }: { stageId: string }) {
  const stageDef = getActiveStage(stageId);
  const Icon = stageDef ? ICON_MAP[stageDef.icon] : undefined;

  return (
    <section
      data-testid="stage-content-panel"
      data-stage={stageId}
      className="rounded-lg border p-6 space-y-4"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <div className="flex items-center gap-3">
        {Icon && (
          <span style={{ color: "var(--brand-primary)" }}>
            <Icon className="w-6 h-6" />
          </span>
        )}
        <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
          {stageDef?.label ?? stageId}
        </h2>
      </div>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        Stage workspace for <code className="font-mono">{stageId}</code> — content area.
      </p>
    </section>
  );
}

function WorkflowOverview() {
  return (
    <section
      data-testid="workflow-overview"
      className="rounded-lg border p-6 space-y-4"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <h2
        className="text-lg font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        9-Stage Workflow
      </h2>
      <div className="grid grid-cols-3 gap-3">
        {WORKFLOW_STAGES.map((s) => {
          const Icon = ICON_MAP[s.icon];
          return (
            <Link
              key={s.id}
              to={`/workflow/${s.id}`}
              className="flex items-center gap-2 rounded-md border px-3 py-2 text-sm no-underline transition-colors"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-subtle)",
                color: "var(--text-secondary)",
              }}
            >
              {Icon && <Icon className="w-4 h-4" />}
              <span>{s.label}</span>
            </Link>
          );
        })}
      </div>
    </section>
  );
}
