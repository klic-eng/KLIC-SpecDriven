import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import Workflow from "./Workflow";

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

describe("Workflow view — full-shot", () => {
  it("renders view-root with data-view=workflow", () => {
    renderWithRouter("/workflow");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "workflow");
  });

  it("renders WorkflowStrip at the top", () => {
    renderWithRouter("/workflow");
    const stages = screen.getAllByTestId(/^stage-card/);
    expect(stages.length).toBe(9);
  });

  it("renders 4 KPI cards", () => {
    renderWithRouter("/workflow");
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(4);
  });

  it("renders LineChart for Performance Over Time", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("Performance Over Time")).toBeTruthy();
  });

  it("renders BarChart for Category Comparison", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("Category Comparison")).toBeTruthy();
  });

  it("renders DonutChart for status distribution", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("Stage Distribution")).toBeTruthy();
  });

  it("renders DataTable with workflow items", () => {
    renderWithRouter("/workflow");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders RightSidebar", () => {
    renderWithRouter("/workflow");
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
    expect(screen.getByText("Recent Activity")).toBeTruthy();
  });

  it("renders stage content panel when stage param is present", () => {
    renderWithRouter("/workflow/validate");
    const panel = screen.getByTestId("stage-content-panel");
    expect(panel).toHaveAttribute("data-stage", "validate");
  });

  it("shows overview with charts when no stage param", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("Performance Over Time")).toBeTruthy();
    expect(screen.getByText("Category Comparison")).toBeTruthy();
  });
});
