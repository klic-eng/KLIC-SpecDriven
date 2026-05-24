import { describe, it, expect } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Workflow from "./Workflow";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderWithRouter(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/workflow" element={<Workflow />} />
          <Route path="/workflow/:stage" element={<Workflow />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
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

  it("renders 7 KPI cards", () => {
    renderWithRouter("/workflow");
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(7);
  });

  it("renders LineChart for Performance Over Time", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("성능 추이")).toBeTruthy();
  });

  it("renders BarChart for Category Comparison", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("카테고리 비교")).toBeTruthy();
  });

  it("renders DonutChart for status distribution", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("단계 분포")).toBeTruthy();
  });

  it("renders DataTable with workflow items", () => {
    renderWithRouter("/workflow");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders RightSidebar", () => {
    renderWithRouter("/workflow");
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
    fireEvent.click(screen.getByTestId("right-sidebar-expand"));
    expect(screen.getByText("최근 활동")).toBeTruthy();
  });

  it("renders stage content panel when stage param is present", () => {
    renderWithRouter("/workflow/validate");
    const panel = screen.getByTestId("stage-content-panel");
    expect(panel).toHaveAttribute("data-stage", "validate");
  });

  it("renders stage content panel from legacy stage query", () => {
    renderWithRouter("/workflow?stage=code-review");
    const panel = screen.getByTestId("stage-content-panel");
    expect(panel).toHaveAttribute("data-stage", "code-review");
  });

  it("normalizes legacy workflow stage aliases", () => {
    renderWithRouter("/workflow?stage=security-audit");
    const panel = screen.getByTestId("stage-content-panel");
    expect(panel).toHaveAttribute("data-stage", "quality-check");
  });

  it("shows overview with charts when no stage param", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("성능 추이")).toBeTruthy();
    expect(screen.getByText("카테고리 비교")).toBeTruthy();
  });
});
