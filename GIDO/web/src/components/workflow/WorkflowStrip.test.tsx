import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { WorkflowStrip } from "./WorkflowStrip";
import { WORKFLOW_STAGES } from "@/hooks/useWorkflow";

/**
 * T2-2/T2-3/T2-4 — WorkflowStrip 컴포넌트
 * fulfills: G-UIR-WF-001 (9단계 띠), G-UIR-WF-002 (현재 단계 강조)
 */

function renderStrip(activeStage?: string) {
  return render(
    <MemoryRouter>
      <WorkflowStrip activeStageId={activeStage} />
    </MemoryRouter>,
  );
}

describe("WorkflowStrip", () => {
  it("renders exactly 9 stage cards", () => {
    renderStrip();
    const cards = screen.getAllByTestId(/^stage-card/);
    expect(cards).toHaveLength(9);
  });

  it("fits the 9-stage workflow into an equal-width dashboard grid", () => {
    renderStrip();
    const strip = screen.getByTestId("workflow-strip");
    expect(strip).toHaveClass("grid", "w-full", "grid-cols-3", "md:grid-cols-9");
    expect(strip).not.toHaveClass("overflow-x-auto");

    const cards = screen.getAllByTestId(/^stage-card/);
    cards.forEach((card) => {
      expect(card).toHaveClass("min-w-0");
    });
  });

  it("displays correct stage labels in order", () => {
    renderStrip();
    const labels = screen.getAllByTestId("stage-label").map((el) => el.textContent);
    expect(labels).toEqual(WORKFLOW_STAGES.map((s) => s.label));
  });

  it("renders icon for each stage", () => {
    renderStrip();
    const icons = screen.getAllByTestId("stage-icon");
    expect(icons).toHaveLength(9);
  });

  it("applies active style to the current stage only", () => {
    renderStrip("code-create");
    const activeCard = screen.getByTestId("stage-card-active");
    expect(activeCard).toHaveAttribute("data-stage", "code-create");
    expect(activeCard).toHaveAttribute("data-active", "true");
  });

  it("applies done style to stages before the active one", () => {
    renderStrip("validate");
    const cards = screen.getAllByTestId(/^stage-card/);
    // brainstorm, spec-new → done
    expect(cards[0]).toHaveAttribute("data-status", "done");
    expect(cards[1]).toHaveAttribute("data-status", "done");
    // validate → active
    expect(cards[2]).toHaveAttribute("data-status", "active");
    // quality-check onwards → pending
    expect(cards[3]).toHaveAttribute("data-status", "pending");
  });

  it("all stages are pending when no activeStageId", () => {
    renderStrip();
    const cards = screen.getAllByTestId(/^stage-card/);
    cards.forEach((card) => {
      expect(card).toHaveAttribute("data-status", "pending");
    });
  });

  it("each stage card is a link to /workflow/{stageId}", () => {
    renderStrip();
    const links = screen.getAllByRole("link");
    expect(links[0]).toHaveAttribute("href", "/workflow/brainstorm");
    expect(links[8]).toHaveAttribute("href", "/workflow/code-ship");
  });

  it("uses stage design tokens for active state", () => {
    renderStrip("code-review");
    const activeCard = screen.getByTestId("stage-card-active");
    const style = getComputedStyle(activeCard);
    // 최소 border-color가 설정되어 있는지 확인
    expect(style.getPropertyValue("border-color")).toBeTruthy();
  });
});
