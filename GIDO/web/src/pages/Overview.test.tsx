import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Overview from "./Overview";

vi.mock("@/components/workflow/WorkflowStrip", () => ({
  WorkflowStrip: () => <div data-testid="workflow-strip-mock" />,
}));

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function withQC(ui: React.ReactElement) {
  return <QueryClientProvider client={qc}>{ui}</QueryClientProvider>;
}

describe("Overview page — full-shot", () => {
  it("renders view-root with data-view=overview", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "overview");
  });

  it("renders WorkflowStrip", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByTestId("workflow-strip-mock")).toBeTruthy();
  });

  it("renders KPI grid with 8 cards (API-backed)", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(8);
  });

  it("renders LineChart for Performance Over Time", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByText("성능 추이")).toBeTruthy();
  });

  it("renders 3 donut charts", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByText("상태별")).toBeTruthy();
    expect(screen.getByText("우선순위별")).toBeTruthy();
    expect(screen.getByText("카테고리별")).toBeTruthy();
  });

  it("renders CircularProgress gauge", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByText("전체 상태")).toBeTruthy();
  });

  it("renders DataTable", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders RightSidebar with sections", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
    fireEvent.click(screen.getByTestId("right-sidebar-expand"));
    expect(screen.getByText("최근 활동")).toBeTruthy();
    expect(screen.getByText("빠른 통계")).toBeTruthy();
  });

  it("renders page title", () => {
    render(
      <MemoryRouter>
        {withQC(<Overview />)}
      </MemoryRouter>,
    );
    expect(screen.getByText("운영 센터")).toBeTruthy();
  });
});
