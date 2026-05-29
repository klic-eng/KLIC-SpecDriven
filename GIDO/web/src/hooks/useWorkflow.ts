/**
 * 9단계 워크플로우 데이터 모델
 *
 * fulfills: G-UIR-WF-001 (9단계 띠), G-COR-CONST-004
 *
 * 9단계: Brainstorm → Spec New → Validate → Code Create →
 *        Analyze Gap → Code Review → Quality Check → Gate Check → Code Ship
 */

export interface WorkflowStage {
  id: string;
  label: string;
  icon: string;
}

export type StageStatus = "done" | "active" | "pending";

export interface StageWithStatus extends WorkflowStage {
  status: StageStatus;
}

export interface WorkflowState {
  activeStageId: string;
  stages: StageWithStatus[];
}

export const WORKFLOW_STAGES: readonly WorkflowStage[] = [
  { id: "brainstorm", label: "Brainstorm", icon: "Lightbulb" },
  { id: "spec-new", label: "Spec New", icon: "FileText" },
  { id: "validate", label: "Validate", icon: "CheckCircle" },
  { id: "code-create", label: "Code Create", icon: "Code" },
  { id: "analyze-gap", label: "Analyze Gap", icon: "BarChart3" },
  { id: "code-review", label: "Code Review", icon: "GitPullRequest" },
  { id: "quality-check", label: "Quality Check", icon: "ShieldCheck" },
  { id: "gate-check", label: "Gate Check", icon: "Lock" },
  { id: "code-ship", label: "Code Ship", icon: "Rocket" },
] as const;

export function getStageIndex(stageId: string): number {
  return WORKFLOW_STAGES.findIndex((s) => s.id === stageId);
}

export function getActiveStage(stageId: string): WorkflowStage | undefined {
  return WORKFLOW_STAGES.find((s) => s.id === stageId);
}
