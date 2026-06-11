import { useState, useRef, useCallback } from "react";
import { Link } from "react-router-dom";
import {
  WORKFLOW_STAGES,
  getStageIndex,
  type StageStatus,
} from "@/hooks/useWorkflow";
import { ICON_MAP } from "@/lib/icon-registry";

/**
 * WorkflowStrip — 9단계 진행 띠 + 호버 미니맵
 *
 * fulfills: G-UIR-WF-001 (9단계 띠), G-UIR-WF-002 (현재 단계 강조),
 *           G-UIR-WF-004 (호버 미니맵)
 */

interface WorkflowStripProps {
  activeStageId?: string;
  specId?: string;
  stageDetails?: Record<string, WorkflowStageDetail>;
}

export interface WorkflowStageDetail {
  statusLabel?: string;
  specCount?: number;
  taskCount?: number;
  avgDurationHours?: number;
  recentLabel?: string;
}

export function WorkflowStrip({ activeStageId, specId, stageDetails = {} }: WorkflowStripProps) {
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
      data-testid="workflow-strip"
      className="grid w-full grid-cols-3 items-stretch gap-2 px-2 py-3 md:grid-cols-9 relative"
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
            className="min-w-0 rounded-lg border transition-colors relative"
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
              to={`/workflow/${stage.id}${specId ? `?spec=${encodeURIComponent(specId)}` : ""}`}
              className="flex h-full min-h-[72px] min-w-0 flex-col items-center justify-center gap-1.5 px-1.5 py-2 text-center text-[11px] font-medium leading-tight no-underline"
              style={{
                color: isActive
                  ? "var(--stage-fg-active)"
                  : status === "done"
                    ? "var(--stage-fg-done)"
                    : "var(--stage-fg)",
              }}
            >
              {Icon && <Icon className="h-4 w-4 shrink-0" data-testid="stage-icon" />}
              <span className="block max-w-full whitespace-normal break-words" data-testid="stage-label">
                {stage.label}
              </span>
            </Link>

            {showMinimap && (
              <StageMinimap
                stageId={stage.id}
                stageLabel={stage.label}
                status={status}
                detail={stageDetails[stage.id]}
              />
            )}
          </div>
        );
      })}
    </div>
  );
}

function StageMinimap({
  stageId,
  stageLabel,
  status,
  detail,
}: {
  stageId: string;
  stageLabel: string;
  status: StageStatus;
  detail?: WorkflowStageDetail;
}) {
  const rows = stageDetailRows(detail);
  const statusText = detail?.statusLabel ?? stageStatusLabel(status);

  return (
    <div
      data-testid="stage-minimap"
      className="absolute top-full left-1/2 -translate-x-1/2 mt-2 z-10 min-w-[220px] rounded-md border p-3 text-xs shadow-lg"
      style={{
        backgroundColor: "var(--dialog-bg)",
        borderColor: "var(--border-default)",
        color: "var(--text-secondary)",
      }}
      role="tooltip"
    >
      <div className="mb-2 flex items-start justify-between gap-3">
        <div>
          <div className="font-semibold" style={{ color: "var(--text-primary)" }}>
            {localizedStageLabel(stageId, stageLabel)}
          </div>
        </div>
        <span
          className="shrink-0 rounded px-2 py-0.5 text-[11px] font-semibold"
          style={{
            backgroundColor: "var(--bg-inset)",
            color: statusColor(statusText),
          }}
        >
          {statusText}
        </span>
      </div>
      <ul className="space-y-1.5">
        {rows.map((row) => (
          <li key={row.label} className="flex items-start gap-2">
            <span
              aria-hidden="true"
              className="mt-[0.45rem] h-1.5 w-1.5 shrink-0 rounded-full"
              style={{ backgroundColor: row.color }}
            />
            <span className="grid min-w-0 flex-1 grid-cols-[4.75rem_1fr] gap-2">
              <span style={{ color: "var(--text-muted)" }}>{row.label}</span>
              <span className="min-w-0 break-words font-medium" style={{ color: "var(--text-primary)" }}>
                {row.value}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function localizedStageLabel(stageId: string, fallback: string): string {
  return ({
    brainstorm: "브레인스토밍",
    "spec-new": "스펙 신규",
    validate: "검증",
    "code-create": "코드 생성",
    "analyze-gap": "갭 분석",
    "code-review": "코드 리뷰",
    "quality-check": "품질 검사",
    "gate-check": "게이트 확인",
    "code-ship": "코드 출하",
  } as Record<string, string>)[stageId] ?? fallback;
}

function stageStatusLabel(status: StageStatus): string {
  return ({
    done: "완료",
    active: "진행 중",
    pending: "대기",
  } as Record<StageStatus, string>)[status];
}

function stageDetailRows(detail?: WorkflowStageDetail) {
  const rows: { label: string; value: string; color: string }[] = [];
  if (typeof detail?.specCount === "number") {
    rows.push({ label: "스펙 수", value: `${detail.specCount}건`, color: "var(--brand-primary)" });
  }
  if (typeof detail?.taskCount === "number") {
    rows.push({ label: "작업 수", value: `${detail.taskCount}건`, color: "var(--status-success)" });
  }
  rows.push({ label: "평균 시간", value: formatStageHours(detail?.avgDurationHours), color: "var(--brand-accent)" });
  rows.push({ label: "최근 활동", value: detail?.recentLabel ?? "없음", color: "var(--status-warning)" });
  return rows;
}

function statusColor(statusLabel: string): string {
  if (statusLabel === "완료") return "var(--status-success)";
  if (statusLabel === "진행 중") return "var(--brand-primary)";
  if (statusLabel === "차단") return "var(--status-danger)";
  return "var(--text-muted)";
}

function formatStageHours(value?: number): string {
  if (typeof value !== "number") return "--";
  if (!Number.isFinite(value) || value <= 0) return "--";
  return `${Number.isInteger(value) ? value : value.toFixed(1)}h`;
}
