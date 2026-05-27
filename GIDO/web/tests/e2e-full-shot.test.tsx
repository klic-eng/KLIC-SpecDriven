/**
 * E2E full-shot test — Phase 4, T4-2
 *
 * fulfills: AC-9 (프론트엔드 전환)
 * 모든 뷰가 TanStack Query 훅과 함께 렌더링되는지 검증한다.
 * API 모킹 없이 FALLBACK 데이터로 렌더링되는 것을 기본 동작으로 한다.
 */
import { describe, it, expect } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";
import Overview from "@/pages/Overview";
import SpecManagement from "@/pages/SpecManagement";
import Workflow from "@/pages/Workflow";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";
import WebAnalysis from "@/pages/WebAnalysis";
import CopulaGraph from "@/pages/CopulaGraph";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function wrap(ui: React.ReactElement, path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <SpecFocusProvider>
        <Routes>
          <Route path="/" element={<Overview />} />
          <Route path="/specs" element={<SpecManagement />} />
          <Route path="/workflow" element={<Workflow />} />
          <Route path="/analyze" element={<WebAnalysis />} />
          <Route path="/quality" element={<QualityCompliance />} />
          <Route path="/engines" element={<AiEngines />} />
          <Route path="/engines/:engine" element={<AiEngines />} />
          <Route path="/copula" element={<CopulaGraph />} />
          <Route path="/projects" element={<Projects />} />
          <Route path="/projects/:id" element={<Projects />} />
        </Routes>
        </SpecFocusProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("E2E full-shot — all views render with API hooks (AC-9)", () => {
  // ── Overview (Phase 1) ──

  it("Overview renders 8 KPI cards from useKpiDashboard", () => {
    wrap(<Overview />, "/");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "overview");
    const kpis = screen.getAllByTestId("kpi-card");
    expect(kpis).toHaveLength(8);
  });

  // ── Workflow (Phase 2) ──

  it("Spec management renders 8 KPI cards and a data table", () => {
    wrap(<SpecManagement />, "/specs");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "specs");
    expect(screen.getAllByTestId("kpi-card")).toHaveLength(8);
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("Workflow renders view-root and page structure", () => {
    wrap(<Workflow />, "/workflow");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "workflow");
  });

  it("Workflow renders 7 KPI cards from useWorkflowMetrics", () => {
    wrap(<Workflow />, "/workflow");
    const kpis = screen.getAllByTestId("kpi-card");
    expect(kpis).toHaveLength(7);
  });

  // ── Quality (Phase 2) ──

  it("WebAnalysis renders stepper, tabs and screen table", () => {
    wrap(<WebAnalysis />, "/analyze");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "web-analysis");
    expect(screen.getByText("WCAG 2.2")).toBeTruthy();
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("QualityCompliance renders view-root", () => {
    wrap(<QualityCompliance />, "/quality");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "quality");
  });

  it("QualityCompliance renders KPI cards from useQualityDashboard", () => {
    wrap(<QualityCompliance />, "/quality");
    const kpis = screen.getAllByTestId("kpi-card");
    expect(kpis.length).toBeGreaterThanOrEqual(1);
  });

  // ── AI Engines (Phase 3) ──

  it("AiEngines renders 4 engine cards from useEnginesStatus", () => {
    wrap(<AiEngines />, "/engines");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "engines");
    const cards = screen.getAllByTestId(/engine-card-/);
    expect(cards).toHaveLength(4);
  });

  it("AiEngines renders 4 agent metric KPI cards from useEngineMetrics", () => {
    wrap(<AiEngines />, "/engines");
    const kpis = screen.getAllByTestId("kpi-card");
    expect(kpis).toHaveLength(4);
  });

  it("AiEngines renders config form from useEngineConfig", () => {
    wrap(<AiEngines />, "/engines");
    expect(screen.getByTestId("engine-config-form")).toBeTruthy();
  });

  it("AiEngines renders autonomous mode toggle", () => {
    wrap(<AiEngines />, "/engines");
    expect(screen.getByTestId("autonomous-mode-toggle")).toBeTruthy();
  });

  it("AiEngines renders execution log from useEngineLogs", () => {
    wrap(<AiEngines />, "/engines");
    expect(screen.getByTestId("execution-log")).toBeTruthy();
  });

  it("AiEngines detail panel renders for engine param", () => {
    wrap(<AiEngines />, "/engines/sponte");
    expect(screen.getByTestId("engine-detail-panel")).toHaveAttribute("data-engine", "sponte");
  });

  it("CopulaGraph renders 6 KPI cards and graph inspector", () => {
    wrap(<CopulaGraph />, "/copula");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "copula");
    expect(screen.getAllByTestId("kpi-card")).toHaveLength(6);
    expect(screen.getByTestId("copula-graph")).toBeTruthy();
    expect(screen.getByTestId("copula-classification-legend")).toHaveTextContent("Platform");
    expect(screen.getByTestId("copula-classification-legend")).toHaveTextContent("Requirement");
    expect(screen.getByTestId("copula-layout-classified")).toHaveAttribute("aria-pressed", "true");
    fireEvent.click(screen.getByTestId("copula-filter-toggle"));
    expect(screen.getByTestId("copula-filter-panel")).toBeTruthy();
    fireEvent.click(screen.getByTestId("copula-filter-type-code"));
    expect(screen.getByTestId("copula-filter-summary")).toHaveTextContent("1 / 6");
    expect(screen.getByTestId("copula-classification-legend")).toHaveTextContent("Code");
    fireEvent.click(screen.getByTestId("copula-layout-large-graph"));
    expect(screen.getByTestId("copula-3d-large-graph")).toBeTruthy();
    fireEvent.click(screen.getByTestId("copula-layout-auto-orbit"));
    expect(screen.getByTestId("copula-3d-orbit-graph")).toBeTruthy();
    expect(screen.getByTestId("copula-inspector")).toBeTruthy();
  });

  // ── Projects (Phase 3) ──

  it("Projects renders view-root with data-view=projects", () => {
    wrap(<Projects />, "/projects");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "projects");
  });

  it("Projects renders 8 KPI cards from useProjectMetrics", () => {
    wrap(<Projects />, "/projects");
    const kpis = screen.getAllByTestId("kpi-card");
    expect(kpis).toHaveLength(8);
  });

  it("Projects renders DataTable from useProjects", () => {
    wrap(<Projects />, "/projects");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("Projects detail renders workflow strip from useProjects", () => {
    wrap(<Projects />, "/projects/test-spec");
    expect(screen.getByTestId("project-workspace")).toBeTruthy();
  });

  // ── Cross-cutting: all views have consistent structure ──

  it("all views have a view-root with data-view attribute", () => {
    const views = [
      { component: <Overview />, path: "/", expected: "overview" },
      { component: <Workflow />, path: "/workflow", expected: "workflow" },
      { component: <QualityCompliance />, path: "/quality", expected: "quality" },
      { component: <AiEngines />, path: "/engines", expected: "engines" },
      { component: <CopulaGraph />, path: "/copula", expected: "copula" },
      { component: <Projects />, path: "/projects", expected: "projects" },
    ];

    for (const { component, path, expected } of views) {
      const { unmount } = wrap(component, path);
      const root = screen.getByTestId("view-root");
      expect(root).toHaveAttribute("data-view", expected);
      unmount();
    }
  });
});
