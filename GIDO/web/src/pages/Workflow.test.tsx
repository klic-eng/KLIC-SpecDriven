import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Workflow from "./Workflow";

vi.mock("@/hooks/useSpecs", () => ({
  useSpecs: () => ({
    data: {
      specs: [
        {
          id: "gido-dashboard-backend",
          title: "GIDO 대시보드 Backend API",
          tier: "core",
          status: "review",
          priority: "high",
          created_at: "2026-01-25",
          updated_at: "2026-01-25",
          tags: ["dashboard", "api"],
          requirements: { total: 1, mvp: 1, core: 0, product: 0, rfp: 0 },
          quality_score: 82,
        },
      ],
      total: 1,
      filters: { tier: null, status: "review", search: null },
    },
    isLoading: false,
    error: null,
  }),
  useSpec: (id: string) => ({
    data: id
      ? {
          id,
          title: "GIDO 대시보드 Backend API",
          metadata: {
            version: "1.0.0",
            tier: "core",
            status: "approved",
            priority: "high",
            tags: ["dashboard", "api"],
            created_at: "2026-01-25",
            updated_at: "2026-01-25",
          },
          content: {
            requirements: [
              "# GIDO 대시보드 API 요구사항",
              "",
              "## 1. 요구사항",
              "",
              "🟢 **[G-SFR-WF-001]** WHEN 대시보드를 열면 THE SYSTEM SHALL KPI를 제공한다.",
            ].join("\n"),
            design: [
              "# Dashboard API 설계",
              "",
              "## API 계약",
              "",
              "| Method | Path |",
              "| --- | --- |",
              "| GET | /api/kpi |",
            ].join("\n"),
            tasks: "- [ ] KPI API 구현\n- [ ] 워크플로우 API 연결",
            acceptance: null,
          },
          requirements: [
            {
              id: "G-SFR-WF-001",
              tier: "mvp",
              keyword: "SHALL",
              description: "KPI를 제공한다.",
              implemented: false,
            },
          ],
          sync_status: { implemented: 0, missing: 1, rate: 0 },
          quality: {
            overall_score: 82,
            trust10: {
              tested: 80,
              readable: 85,
              unified: 80,
              secured: 70,
              trackable: 95,
              details: {
                test_files_count: 0,
                source_files_count: 0,
                has_test_dir: false,
                has_coverage_config: false,
                avg_file_lines: 0,
                has_readme: false,
                comment_ratio: 0,
                has_lint_config: false,
                has_formatter_config: false,
                has_editorconfig: false,
                security_issues_count: 0,
                has_gitignore: true,
                has_git: true,
                has_ci_config: false,
              },
            },
          },
        }
      : undefined,
    isLoading: false,
    error: null,
  }),
}));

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

  it("does not render unavailable workflow duration as zero hours", () => {
    renderWithRouter("/workflow");
    const metricsSection = screen.getByLabelText("Workflow Metrics");
    const leadTimeCard = within(metricsSection)
      .getByText("평균 리드타임")
      .closest("[data-testid='kpi-card']");

    expect(leadTimeCard).toBeTruthy();
    expect(within(leadTimeCard as HTMLElement).getByText("--")).toBeTruthy();
    expect(within(metricsSection).queryByText("0h")).toBeNull();
    expect(within(metricsSection).queryByText("0.0h")).toBeNull();
  });

  it("renders LineChart for Performance Over Time", () => {
    renderWithRouter("/workflow");
    expect(screen.getByText("성능 추이")).toBeTruthy();
  });

  it("does not render synthetic performance trend data when quality trends are empty", () => {
    renderWithRouter("/workflow");
    const chart = screen.getByTestId("line-chart-wrapper");
    expect(within(chart).queryByText("W1")).toBeNull();
    expect(within(chart).queryByText("W6")).toBeNull();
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

  it("does not render unavailable stage duration as zero hours", () => {
    renderWithRouter("/workflow/validate");
    const panel = screen.getByTestId("stage-content-panel");
    const durationCard = within(panel)
      .getByText("평균 소요")
      .closest("[data-testid='kpi-card']");

    expect(durationCard).toBeTruthy();
    expect(within(durationCard as HTMLElement).getByText("--")).toBeTruthy();
    expect(within(panel).queryByText("0h")).toBeNull();
    expect(within(panel).queryByText("0.0h")).toBeNull();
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
    expect(screen.getByTestId("selected-spec-files")).toBeTruthy();
    expect(screen.getByTestId("spec-file-requirements.md")).toHaveTextContent("requirements.md");
    expect(screen.getByTestId("spec-file-design.md")).toHaveTextContent("design.md");
    expect(screen.getByTestId("spec-file-tasks.md")).toHaveTextContent("tasks.md");
    expect(screen.getByTestId("spec-file-acceptance.md")).toHaveTextContent("미작성");
    expect(screen.getByTestId("spec-markdown-preview")).toHaveTextContent("GIDO 대시보드 API 요구사항");
  });

  it("switches the selected spec markdown preview by file", () => {
    renderWithRouter("/workflow?spec=gido-dashboard-backend");

    fireEvent.click(screen.getByTestId("spec-file-design.md"));

    expect(screen.getByTestId("spec-markdown-preview")).toHaveTextContent("Dashboard API 설계");
    expect(screen.getByTestId("spec-markdown-preview")).toHaveTextContent("API 계약");
  });

  it("keeps the selected spec when moving between workflow stages", () => {
    renderWithRouter("/workflow/code-create?spec=gido-dashboard-backend");

    expect(screen.getByTestId("spec-workflow-panel")).toHaveAttribute("data-stage", "code-create");
    expect(screen.getByTestId("stage-card-active")).toHaveAttribute("data-stage", "code-create");
    expect(screen.queryByTestId("spec-stage-active")).toBeNull();
    expect(screen.queryAllByTestId("spec-stage-card")).toHaveLength(0);
    expect(screen.getAllByTestId(/^stage-card/)).toHaveLength(9);
    expect(screen.getAllByRole("link", { name: /Validate/ })[0]).toHaveAttribute("href", "/workflow/validate?spec=gido-dashboard-backend");
  });
});
