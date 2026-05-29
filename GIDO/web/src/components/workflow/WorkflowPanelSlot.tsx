import { CodeCreatePanel } from "./panels/CodeCreatePanel";
import { CodeReviewPanel } from "./panels/CodeReviewPanel";
import { GateCheckPanel } from "./panels/GateCheckPanel";

const PANEL_MAP = {
  "code-create": CodeCreatePanel,
  "code-review": CodeReviewPanel,
  "gate-check": GateCheckPanel,
} as const;

// eslint-disable-next-line react-refresh/only-export-components
export const TARGETED_STAGES = new Set(Object.keys(PANEL_MAP));

export interface WorkflowStagePanelProps {
  onTrigger: (action: string, specId: string) => void;
}

interface WorkflowPanelSlotProps {
  stageId: string;
  onTrigger: (action: string, specId: string) => void;
}

export function WorkflowPanelSlot({ stageId, onTrigger }: WorkflowPanelSlotProps) {
  const Panel = PANEL_MAP[stageId as keyof typeof PANEL_MAP];
  if (!Panel) return null;
  return <Panel onTrigger={onTrigger} />;
}
