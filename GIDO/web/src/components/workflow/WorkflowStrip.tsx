import { useState, useRef, useCallback } from "react";
import { Link } from "react-router-dom";
import {
  WORKFLOW_STAGES,
  getStageIndex,
  type StageStatus,
} from "@/hooks/useWorkflow";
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
 * WorkflowStrip — 9단계 진행 띠 + 호버 미니맵
 *
 * fulfills: G-UIR-WF-001 (9단계 띠), G-UIR-WF-002 (현재 단계 강조),
 *           G-UIR-WF-004 (호버 미니맵)
 */

const ICON_MAP: Record<string, React.ComponentType<{ className?: string }>> = {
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

interface WorkflowStripProps {
  activeStageId?: string;
}

export function WorkflowStrip({ activeStageId }: WorkflowStripProps) {
  const activeIdx = activeStageId ? getStageIndex(activeStageId) : -1;
  const [hoveredStage, setHoveredStage] = useState<string | null>(null);
  const hoverTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const handleMouseEnter = useCallback((stageId: string) => {
    hoverTimer.current = setTimeout(() => {
      setHoveredStage(stageId);
    }, 200);
  }, []);

  const handleMouseLeave = useCallback(() => {
    if (hoverTimer.current) clearTimeout(hoverTimer.current);
    setHoveredStage(null);
  }, []);

  return (
    <div
      className="flex items-stretch gap-2 overflow-x-auto py-3 px-2 relative"
      role="list"
      aria-label="Workflow stages"
    >
      {WORKFLOW_STAGES.map((stage, i) => {
        let status: StageStatus = "pending";
        if (activeIdx >= 0) {
          if (i < activeIdx) status = "done";
          else if (i === activeIdx) status = "active";
        }
        const isActive = status === "active";
        const Icon = ICON_MAP[stage.icon];
        const showMinimap = hoveredStage === stage.id;

        return (
          <div
            key={stage.id}
            role="listitem"
            data-testid={isActive ? "stage-card-active" : "stage-card"}
            data-stage={stage.id}
            data-status={status}
            data-active={isActive}
            className="rounded-lg border min-w-[100px] transition-colors relative"
            style={{
              backgroundColor: isActive
                ? "var(--stage-bg-active)"
                : "var(--stage-bg)",
              borderColor: isActive
                ? "var(--stage-border-active)"
                : "var(--stage-border)",
            }}
            onMouseEnter={() => handleMouseEnter(stage.id)}
            onMouseLeave={handleMouseLeave}
          >
            <Link
              to={`/workflow/${stage.id}`}
              className="flex flex-col items-center gap-1.5 px-3 py-2.5 text-xs font-medium no-underline"
              style={{
                color: isActive
                  ? "var(--stage-fg-active)"
                  : status === "done"
                    ? "var(--stage-fg-done)"
                    : "var(--stage-fg)",
              }}
            >
              {Icon && <Icon className="w-5 h-5" data-testid="stage-icon" />}
              <span data-testid="stage-label">{stage.label}</span>
            </Link>

            {showMinimap && (
              <StageMinimap stageId={stage.id} status={status} />
            )}
          </div>
        );
      })}
    </div>
  );
}

function StageMinimap({ stageId, status }: { stageId: string; status: StageStatus }) {
  return (
    <div
      data-testid="stage-minimap"
      className="absolute top-full left-1/2 -translate-x-1/2 mt-2 z-10 rounded-md border p-2 min-w-[140px] text-xs"
      style={{
        backgroundColor: "var(--dialog-bg)",
        borderColor: "var(--border-default)",
        color: "var(--text-secondary)",
      }}
      role="tooltip"
    >
      <div className="font-semibold mb-1" style={{ color: "var(--text-primary)" }}>
        {stageId}
      </div>
      <div className="space-y-0.5">
        <div>Status: {status}</div>
        <div>Avg time: —</div>
        <div>Recent: —</div>
      </div>
    </div>
  );
}
