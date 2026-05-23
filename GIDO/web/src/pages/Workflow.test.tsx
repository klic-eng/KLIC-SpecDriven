import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import Workflow from "./Workflow";

/**
 * T6-1 — Workflow 뷰 (9단계 통합)
 * fulfills: G-SFR-IA-002 (SpecList/SpecDetail/Validation/AutoFix/HadaReview/Diff 흡수)
 */

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/workflow" element={<Workflow />} />
        <Route path="/workflow/:stage" element={<Workflow />} />
      </Routes>
    </MemoryRouter>,
  );
}

describe("Workflow view", () => {
  it("renders WorkflowStrip at the top", () => {
    renderWithRouter("/workflow");
    const stages = screen.getAllByTestId(/^stage-card/);
    expect(stages.length).toBe(9);
  });

  it("shows stage content panel when stage param is present", () => {
    renderWithRouter("/workflow/validate");
    const panel = screen.getByTestId("stage-content-panel");
    expect(panel).toHaveAttribute("data-stage", "validate");
  });

  it("shows overview panel when no stage param", () => {
    renderWithRouter("/workflow");
    const overview = screen.getByTestId("workflow-overview");
    expect(overview).toBeTruthy();
  });

  it("renders stage title matching the active stage", () => {
    renderWithRouter("/workflow/code-create");
    const matches = screen.getAllByText("Code Create");
    expect(matches.length).toBeGreaterThanOrEqual(2);
  });

  it("links in WorkflowStrip navigate to correct stage paths", () => {
    renderWithRouter("/workflow");
    const links = screen.getAllByRole("link");
    const hrefs = links.map((a) => a.getAttribute("href"));
    expect(hrefs).toContain("/workflow/brainstorm");
    expect(hrefs).toContain("/workflow/code-ship");
  });
});
