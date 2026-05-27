import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Overview from "./Overview";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";

vi.mock("@/components/workflow/WorkflowStrip", () => ({
  WorkflowStrip: () => <div data-testid="workflow-strip-mock" />,
}));

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function withQC(ui: React.ReactElement) {
  return <QueryClientProvider client={qc}>{ui}</QueryClientProvider>;
}

function renderOverview(path = "/") {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <SpecFocusProvider>
        {withQC(<Overview />)}
      </SpecFocusProvider>
    </MemoryRouter>,
  );
}

describe("Overview page — full-shot", () => {
  it("renders view-root with data-view=overview", () => {
    renderOverview();
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "overview");
  });

  it("renders WorkflowStrip", () => {
    renderOverview();
    expect(screen.getByTestId("workflow-strip-mock")).toBeTruthy();
  });

  it("renders KPI grid with 8 cards (API-backed)", () => {
    renderOverview();
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(8);
  });

  it("renders LineChart for Performance Over Time", () => {
    renderOverview();
    expect(screen.getByText("성능 추이")).toBeTruthy();
  });

  it("renders 3 donut charts", () => {
    renderOverview();
    expect(screen.getByText("상태별")).toBeTruthy();
    expect(screen.getByText("우선순위별")).toBeTruthy();
    expect(screen.getByText("카테고리별")).toBeTruthy();
  });

  it("renders CircularProgress gauge", () => {
    renderOverview();
    expect(screen.getByText("전체 상태")).toBeTruthy();
  });

  it("renders DataTable", () => {
    renderOverview();
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders RightSidebar with sections", () => {
    renderOverview();
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
    fireEvent.click(screen.getByTestId("right-sidebar-expand"));
    expect(screen.getByText("최근 활동")).toBeTruthy();
    expect(screen.getByText("빠른 통계")).toBeTruthy();
  });

  it("renders page title", () => {
    renderOverview();
    expect(screen.getByText("운영 센터")).toBeTruthy();
  });

  it("does not show clear-focus button when no spec focused", () => {
    renderOverview();
    expect(screen.queryByTestId("clear-focus-btn")).toBeNull();
  });

  it("does not show clear-focus button in header when no spec focused", () => {
    renderOverview();
    expect(screen.queryByTestId("clear-spec-focus")).toBeNull();
  });
});

describe("Overview page — spec focus", () => {
  it("renders focused view when spec is in URL", () => {
    renderOverview("/?spec=test-spec");
    // Title should include spec name (from mocked useSpec)
    expect(screen.getByTestId("clear-focus-btn")).toBeTruthy();
  });
});
