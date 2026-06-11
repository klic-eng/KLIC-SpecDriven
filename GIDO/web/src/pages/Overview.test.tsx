import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen, within } from "@testing-library/react";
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

  it("does not render synthetic fallback records when API data is empty", () => {
    renderOverview();
    expect(screen.queryByText("User Auth")).toBeNull();
    expect(screen.queryByText("Claude Agent")).toBeNull();
    expect(screen.getByText("에이전트 상태 데이터 없음")).toBeTruthy();
  });

  it("does not render synthetic overview operational metrics when APIs are empty", () => {
    renderOverview();

    expect(screen.queryByText("0.78")).toBeNull();
    expect(screen.queryByText("31.0%")).toBeNull();
    expect(screen.queryByText("18.7")).toBeNull();
    expect(screen.queryByText("3.2%")).toBeNull();
    expect(screen.queryByText("LIVE")).toBeNull();

    const systemPanel = screen.getByText("시스템 상태").closest("section");
    expect(systemPanel).toBeTruthy();
    expect(within(systemPanel as HTMLElement).getByRole("img", { name: "CPU --" })).toBeTruthy();
    expect(within(systemPanel as HTMLElement).getByRole("img", { name: "메모리 --" })).toBeTruthy();
    expect(within(systemPanel as HTMLElement).getByRole("img", { name: "디스크 --" })).toBeTruthy();
    expect(within(systemPanel as HTMLElement).getByText("네트워크")).toBeTruthy();
    expect(within(systemPanel as HTMLElement).getAllByText("--").length).toBeGreaterThan(0);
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

// T12-6 — G-UIR-OV-006: Overview는 전사 관제 단일 역할만. focused 뷰 제거됨.
describe("Overview page — spec focus removed (T12-6)", () => {
  it("does NOT render focused-spec view — clear-focus-btn absent even when spec is in URL", () => {
    renderOverview("/?spec=test-spec");
    // Overview는 더 이상 focused 뷰로 변신하지 않음. 헤더 드롭다운은 /specs/:id로 이동.
    expect(screen.queryByTestId("clear-focus-btn")).toBeNull();
  });

  it("still renders global overview content (not a spec detail) when spec param is present", () => {
    renderOverview("/?spec=test-spec");
    // 관제 대시보드는 그대로 유지
    expect(screen.getByText("운영 센터")).toBeTruthy();
  });
});
