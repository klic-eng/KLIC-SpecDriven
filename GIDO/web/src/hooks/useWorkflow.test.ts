import { describe, it, expect } from "vitest";
import {
  WORKFLOW_STAGES,
  type WorkflowState,
  getStageIndex,
  getActiveStage,
} from "./useWorkflow";

/**
 * T2-1 — 9단계 데이터 모델 + API 훅
 * fulfills: G-UIR-WF-001, G-COR-CONST-004
 */

describe("useWorkflow — 9단계 데이터 모델", () => {
  it("defines exactly 9 stages", () => {
    expect(WORKFLOW_STAGES).toHaveLength(9);
  });

  it("stages are in spec order", () => {
    const ids = WORKFLOW_STAGES.map((s) => s.id);
    expect(ids).toEqual([
      "brainstorm",
      "spec-new",
      "validate",
      "code-create",
      "analyze-gap",
      "code-review",
      "quality-check",
      "gate-check",
      "code-ship",
    ]);
  });

  it("each stage has id, label, icon string", () => {
    for (const stage of WORKFLOW_STAGES) {
      expect(stage.id).toBeTruthy();
      expect(stage.label).toBeTruthy();
      expect(typeof stage.icon).toBe("string");
    }
  });

  it("getStageIndex returns correct 0-based index", () => {
    expect(getStageIndex("brainstorm")).toBe(0);
    expect(getStageIndex("code-create")).toBe(3);
    expect(getStageIndex("code-ship")).toBe(8);
  });

  it("getStageIndex returns -1 for unknown stage", () => {
    expect(getStageIndex("unknown")).toBe(-1);
  });

  it("getActiveStage returns the stage matching activeStageId", () => {
    const stage = getActiveStage("validate");
    expect(stage?.id).toBe("validate");
    expect(stage?.label).toBe("Validate");
  });

  it("getActiveStage returns undefined for unknown id", () => {
    expect(getActiveStage("unknown")).toBeUndefined();
  });

  it("WorkflowState type accepts valid data", () => {
    const state: WorkflowState = {
      activeStageId: "code-create",
      stages: WORKFLOW_STAGES.map((s, i) => ({
        ...s,
        status: i < 3 ? ("done" as const) : i === 3 ? ("active" as const) : ("pending" as const),
      })),
    };
    expect(state.stages).toHaveLength(9);
    expect(state.stages[3].status).toBe("active");
  });
});
