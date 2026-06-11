import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { WorkflowStrip, type WorkflowStageDetail } from "./WorkflowStrip";

/**
 * T9-1 — 호버 미니맵
 * fulfills: G-UIR-WF-004 (200ms+ 호버 시 미니카드)
 */

function renderStrip(
  activeStageId?: string,
  stageDetails?: Record<string, WorkflowStageDetail>,
) {
  return render(
    <MemoryRouter initialEntries={["/workflow"]}>
      <Routes>
        <Route path="/workflow" element={
          <WorkflowStrip activeStageId={activeStageId} stageDetails={stageDetails} />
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
    renderStrip("code-create", {
      "code-create": {
        statusLabel: "진행 중",
        taskCount: 2,
        avgDurationHours: 3,
        recentLabel: "구현 작업",
      },
    });

    const firstStage = screen.getByTestId("stage-card-active");
    await user.hover(firstStage);

    const minimap = await screen.findByTestId("stage-minimap", undefined, { timeout: 1000 });
    expect(minimap).toHaveTextContent("코드 생성");
    expect(minimap).toHaveTextContent("진행 중");
    expect(minimap).toHaveTextContent("작업 수");
    expect(minimap).toHaveTextContent("2건");
    expect(minimap).toHaveTextContent("평균 시간");
    expect(minimap).toHaveTextContent("3h");
    expect(minimap).toHaveTextContent("최근 활동");
    expect(minimap).toHaveTextContent("구현 작업");
    expect(minimap).not.toHaveTextContent("Status");
    expect(minimap).not.toHaveTextContent("Avg time");
    expect(minimap).not.toHaveTextContent("Recent");
  });

  it("renders the minimap as a decorated bullet list", async () => {
    const user = userEvent.setup({ delay: null });
    renderStrip("code-create", {
      "code-create": {
        statusLabel: "진행 중",
        specCount: 1,
        taskCount: 2,
        avgDurationHours: 3,
        recentLabel: "구현 작업",
      },
    });

    await user.hover(screen.getByTestId("stage-card-active"));

    const minimap = await screen.findByTestId("stage-minimap", undefined, { timeout: 1000 });
    expect(minimap).toHaveClass("shadow-lg", "p-3");
    expect(minimap).not.toHaveTextContent("단계 미니맵");
    const bullets = minimap.querySelectorAll("li > span[aria-hidden='true']");
    expect(bullets).toHaveLength(4);
  });

  it("does not render unavailable average time as zero hours", async () => {
    const user = userEvent.setup({ delay: null });
    renderStrip("code-create", {
      "code-create": {
        statusLabel: "진행 중",
        avgDurationHours: 0,
        recentLabel: "구현 작업",
      },
    });

    await user.hover(screen.getByTestId("stage-card-active"));

    const minimap = await screen.findByTestId("stage-minimap", undefined, { timeout: 1000 });
    expect(minimap).toHaveTextContent("평균 시간");
    expect(minimap).toHaveTextContent("--");
    expect(minimap).not.toHaveTextContent("0h");
    expect(minimap).not.toHaveTextContent("0.0h");
  });
});
