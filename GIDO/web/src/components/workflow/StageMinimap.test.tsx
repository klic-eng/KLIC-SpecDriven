import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { WorkflowStrip } from "./WorkflowStrip";

/**
 * T9-1 — 호버 미니맵
 * fulfills: G-UIR-WF-004 (200ms+ 호버 시 미니카드)
 */

function renderStrip(activeStageId?: string) {
  return render(
    <MemoryRouter initialEntries={["/workflow"]}>
      <Routes>
        <Route path="/workflow" element={
          <WorkflowStrip activeStageId={activeStageId} />
        } />
      </Routes>
    </MemoryRouter>,
  );
}

describe("StageMinimap", () => {
  it("renders minimap on hover after delay", async () => {
    const user = userEvent.setup({ delay: null });
    renderStrip("code-create");

    const firstStage = screen.getByTestId("stage-card-active");
    await user.hover(firstStage);

    // Minimap should appear (tooltip with stage info)
    const minimap = await screen.findByTestId("stage-minimap", undefined, { timeout: 1000 });
    expect(minimap).toBeTruthy();
  });

  it("minimap shows activity info", async () => {
    const user = userEvent.setup({ delay: null });
    renderStrip("code-create");

    const firstStage = screen.getByTestId("stage-card-active");
    await user.hover(firstStage);

    const minimap = await screen.findByTestId("stage-minimap", undefined, { timeout: 1000 });
    expect(minimap.textContent).toBeTruthy();
  });
});
