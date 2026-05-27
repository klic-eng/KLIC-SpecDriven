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

  it("renders targeted workflow panel from legacy stage query", () => {
    renderWithRouter("/workflow?stage=code-review");
    expect(screen.getByTestId("code-review-panel")).toBeTruthy();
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

  it("renders a single-spec workflow when spec query is present", () => {
    renderWithRouter("/workflow?spec=gido-dashboard-backend");

    const panel = screen.getByTestId("spec-workflow-panel");
    expect(panel).toHaveAttribute("data-spec-id", "gido-dashboard-backend");
    expect(screen.getByText("스펙 전용 워크플로우")).toBeTruthy();
    expect(screen.getAllByText("gido-dashboard-backend").length).toBeGreaterThan(0);
    expect(screen.queryByText("성능 추이")).toBeNull();
    expect(screen.getByRole("link", { name: "갭 분석" })).toHaveAttribute("href", "/quality?tab=gap-analysis&spec=gido-dashboard-backend");
    expect(screen.getByRole("link", { name: "영향 분석" })).toHaveAttribute("href", "/quality?tab=impact&spec=gido-dashboard-backend");
  });

  it("keeps the selected spec when moving between workflow stages", () => {
    renderWithRouter("/workflow/code-create?spec=gido-dashboard-backend");

    expect(screen.getByTestId("spec-workflow-panel")).toHaveAttribute("data-stage", "code-create");
    expect(screen.getByTestId("spec-stage-active")).toHaveAttribute("data-stage", "code-create");
    expect(screen.getAllByRole("link", { name: /Validate/ })[0]).toHaveAttribute("href", "/workflow/validate?spec=gido-dashboard-backend");
  });
});
