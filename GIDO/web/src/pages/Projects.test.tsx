import { afterEach, describe, it, expect, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Projects from "./Projects";

function renderWithRouter(path: string) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/projects" element={<Projects />} />
          <Route path="/projects/:id" element={<Projects />} />
          <Route path="/projects/:id/:tab" element={<Projects />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

function jsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    status: 200,
    json: () => Promise.resolve(body),
  } as Response);
}

describe("Projects view — full-shot", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("renders view-root with data-view=projects", () => {
    renderWithRouter("/projects");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "projects");
  });

  it("renders page title", () => {
    renderWithRouter("/projects");
    expect(screen.getByText("프로젝트")).toBeTruthy();
  });

  it("renders 8 KPI cards", () => {
    renderWithRouter("/projects");
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(8);
  });

  it("does not render synthetic lead time or quality gate KPI values", () => {
    renderWithRouter("/projects");
    expect(screen.queryByText("18.4h")).toBeNull();
    expect(screen.queryByText("92.1%")).toBeNull();
  });

  it("renders 2 CircularProgress gauges", () => {
    renderWithRouter("/projects");
    const gauges = screen.getAllByTestId("circular-progress");
    expect(gauges.length).toBeGreaterThanOrEqual(2);
  });

  it("renders BarChart for weekly progress", () => {
    renderWithRouter("/projects");
    expect(screen.getByText("주간 진행")).toBeTruthy();
    expect(screen.getByTestId("bar-chart-wrapper")).toBeTruthy();
  });

  it("does not render synthetic weekly progress when timeline data is empty", () => {
    renderWithRouter("/projects");
    const chart = screen.getByTestId("bar-chart-wrapper");
    expect(within(chart).queryByText("Mon")).toBeNull();
    expect(within(chart).queryByText("Tue")).toBeNull();
    expect(within(chart).queryByText("Fri")).toBeNull();
  });

  it("renders LineChart for project timeline", () => {
    renderWithRouter("/projects");
    expect(screen.getByText("프로젝트 타임라인")).toBeTruthy();
    expect(screen.getByTestId("line-chart-wrapper")).toBeTruthy();
  });

  it("renders DataTable with project list", () => {
    renderWithRouter("/projects");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders TeamManagement section", () => {
    renderWithRouter("/projects");
    expect(screen.getByTestId("team-management")).toBeTruthy();
  });

  it("renders empty team state when project API has no team members", () => {
    renderWithRouter("/projects");
    expect(screen.getByTestId("team-empty")).toHaveTextContent("팀 배정 없음");
  });

  it("renders Create Project button", () => {
    renderWithRouter("/projects");
    expect(screen.getByTestId("create-project-btn")).toBeTruthy();
  });

  it("opens CreateProjectDialog when button clicked", async () => {
    const user = userEvent.setup();
    renderWithRouter("/projects");
    await user.click(screen.getByTestId("create-project-btn"));
    expect(screen.getByTestId("create-project-dialog")).toBeTruthy();
  });

  it("opens CreateProjectDialog from global header create query", () => {
    renderWithRouter("/projects?create=1");
    expect(screen.getByTestId("create-project-dialog")).toBeTruthy();
  });

  it("shows create validation inline instead of using browser alert", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);

    renderWithRouter("/projects");

    await user.click(screen.getByTestId("create-project-btn"));
    await user.click(screen.getByRole("button", { name: "생성" }));

    expect(screen.getByTestId("create-project-message")).toHaveTextContent("프로젝트명을 입력하세요.");
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("shows create failures inline instead of using browser alert", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    const fetch = vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url === "/api/projects" && init?.method === "POST") {
        return Promise.resolve({
          ok: false,
          status: 409,
          statusText: "Conflict",
          json: () => Promise.resolve({ message: "project already exists" }),
        } as Response);
      }
      if (url === "/api/projects/list") return jsonResponse({ projects: [] });
      if (url === "/api/projects/metrics") return jsonResponse({ total_projects: 0, active_members: 0, tasks_due_today: 0, sprint_capacity: 0 });
      if (url === "/api/projects/timeline") return jsonResponse({ months: [] });
      return jsonResponse({});
    });
    vi.stubGlobal("fetch", fetch);

    renderWithRouter("/projects");

    await user.click(screen.getByTestId("create-project-btn"));
    await user.type(screen.getByLabelText("프로젝트명"), "Existing Project");
    await user.click(screen.getByRole("button", { name: "생성" }));

    await screen.findByText("프로젝트 생성 실패: project already exists");
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("renders project detail with 9-stage timeline when id param is present", () => {
    renderWithRouter("/projects/gido-ux-refactor");
    const stages = screen.getAllByTestId(/^project-stage-/);
    expect(stages).toHaveLength(9);
  });

  it("renders workspace panel in project detail", () => {
    renderWithRouter("/projects/gido-ux-refactor");
    expect(screen.getByTestId("project-workspace")).toBeTruthy();
  });
});
