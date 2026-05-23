import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import Projects from "./Projects";

/**
 * T6-4 — Projects 뷰 (목록 + 개별 진입)
 * fulfills: G-SFR-IA-002, G-UIR-PROJ-001
 */

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/projects" element={<Projects />} />
        <Route path="/projects/:id" element={<Projects />} />
        <Route path="/projects/:id/:tab" element={<Projects />} />
      </Routes>
    </MemoryRouter>,
  );
}

describe("Projects view", () => {
  it("renders project list when no id param", () => {
    renderWithRouter("/projects");
    const list = screen.getByTestId("projects-list");
    expect(list).toBeTruthy();
  });

  it("renders 9-stage timeline when id param is present", () => {
    renderWithRouter("/projects/my-project");
    const stages = screen.getAllByTestId(/^project-stage-/);
    expect(stages.length).toBe(9);
  });

  it("renders workspace panel for current stage", () => {
    renderWithRouter("/projects/my-project");
    const workspace = screen.getByTestId("project-workspace");
    expect(workspace).toBeTruthy();
  });

  it("does NOT render KPI cards in project detail", () => {
    renderWithRouter("/projects/my-project");
    expect(screen.queryByTestId("kpi-card")).toBeNull();
  });

  it("does NOT render KPI grid in project detail", () => {
    renderWithRouter("/projects/my-project");
    expect(screen.queryByTestId("kpi-grid")).toBeNull();
  });
});
