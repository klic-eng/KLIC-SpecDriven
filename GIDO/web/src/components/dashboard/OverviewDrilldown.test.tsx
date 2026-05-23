import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import Overview from "@/pages/Overview";

/**
 * T7-4 — Overview → Workflow 드릴다운 라우팅
 * fulfills: G-UIR-WF-003 (단계 카드 클릭 → /workflow/{stage} 이동)
 */

function renderOverview(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/" element={<Overview />} />
      </Routes>
    </MemoryRouter>,
  );
}

describe("Overview drilldown", () => {
  it("WorkflowStrip stage cards are links to /workflow/:stage", () => {
    renderOverview("/");
    const links = screen.getAllByRole("link");
    const hrefs = links.map((a) => a.getAttribute("href"));
    expect(hrefs).toContain("/workflow/brainstorm");
    expect(hrefs).toContain("/workflow/code-ship");
  });

  it("renders AI Engine status widget", () => {
    renderOverview("/");
    expect(screen.getByLabelText("AI Engine Status")).toBeTruthy();
  });

  it("renders domain donut chart", () => {
    renderOverview("/");
    expect(screen.getByLabelText("Domain Distribution")).toBeTruthy();
  });

  it("renders log stream widget", () => {
    renderOverview("/");
    expect(screen.getByLabelText("Recent Logs")).toBeTruthy();
  });
});
