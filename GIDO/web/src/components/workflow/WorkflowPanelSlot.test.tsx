import React from "react";
import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { WorkflowPanelSlot } from "./WorkflowPanelSlot";

vi.mock("./panels/CodeCreatePanel", () => ({
  CodeCreatePanel: () => React.createElement("div", { "data-testid": "code-create-panel" }),
}));
vi.mock("./panels/CodeReviewPanel", () => ({
  CodeReviewPanel: () => React.createElement("div", { "data-testid": "code-review-panel" }),
}));
vi.mock("./panels/GateCheckPanel", () => ({
  GateCheckPanel: () => React.createElement("div", { "data-testid": "gate-check-panel" }),
}));

function renderSlot(stageId: string) {
  return render(<WorkflowPanelSlot stageId={stageId} onTrigger={vi.fn()} />);
}

describe("WorkflowPanelSlot", () => {
  it("renders CodeCreatePanel for code-create", () => {
    renderSlot("code-create");
    expect(screen.getByTestId("code-create-panel")).toBeTruthy();
  });

  it("renders CodeReviewPanel for code-review", () => {
    renderSlot("code-review");
    expect(screen.getByTestId("code-review-panel")).toBeTruthy();
  });

  it("renders GateCheckPanel for gate-check", () => {
    renderSlot("gate-check");
    expect(screen.getByTestId("gate-check-panel")).toBeTruthy();
  });

  it("renders nothing for unknown stage", () => {
    const { container } = renderSlot("brainstorm");
    expect(container.firstChild).toBeNull();
  });
});
