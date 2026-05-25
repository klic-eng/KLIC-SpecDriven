import { describe, it, expect } from "vitest";
import { render, screen, within } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import AiEngines from "./AiEngines";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderWithRouter(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/engines" element={<AiEngines />} />
          <Route path="/engines/:engine" element={<AiEngines />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

const METRICS = ["토큰", "태스크", "추론", "지연 시간"] as const;
const GAUGES = ["메모리", "CPU", "네트워크"] as const;

describe("AiEngines view — full-shot", () => {
  it("renders view-root with data-view=engines", () => {
    renderWithRouter("/engines");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "engines");
  });

  it("renders page title", () => {
    renderWithRouter("/engines");
    expect(screen.getByText("AI 엔진")).toBeTruthy();
  });

  it("renders 4 engine cards", () => {
    renderWithRouter("/engines");
    const cards = screen.getAllByTestId(/engine-card-/);
    expect(cards).toHaveLength(4);
  });

  it("renders 4 agent metric KPI cards", () => {
    renderWithRouter("/engines");
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(4);
    for (const metric of METRICS) {
      expect(screen.getAllByText(new RegExp(metric)).length).toBeGreaterThanOrEqual(1);
    }
  });

  it("renders knowledge graph", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("knowledge-graph")).toBeTruthy();
  });

  it("renders 3 CircularProgress gauges for Memory, CPU, Network", () => {
    renderWithRouter("/engines");
    const gauges = screen.getAllByTestId("circular-progress");
    expect(gauges.length).toBeGreaterThanOrEqual(3);
    for (const gauge of GAUGES) {
      expect(screen.getByText(gauge)).toBeTruthy();
    }
  });

  it("renders engine config form with model, temperature, max tokens", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("engine-config-form")).toBeTruthy();
    expect(screen.getByLabelText(/model/i)).toBeTruthy();
    expect(screen.getByLabelText(/temperature/i)).toBeTruthy();
    expect(screen.getByLabelText(/max tokens/i)).toBeTruthy();
  });

  it("renders autonomous mode toggle", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("autonomous-mode-toggle")).toBeTruthy();
  });

  it("renders execution log container", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("execution-log")).toBeTruthy();
  });

  it("renders engine detail panel when engine param is present", () => {
    renderWithRouter("/engines/sponte");
    const panel = screen.getByTestId("engine-detail-panel");
    expect(panel).toHaveAttribute("data-engine", "sponte");
  });

  it("renders Sponte loop visualization in Sponte detail", () => {
    renderWithRouter("/engines/sponte");
    const loop = screen.getByTestId("sponte-loop-visualization");
    expect(loop).toBeTruthy();
    expect(within(loop).getAllByText("Ratio").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Corpus").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Veritas").length).toBeGreaterThan(0);
    expect(within(loop).getByText("현재 병목")).toBeTruthy();
    expect(within(loop).getByText("다음 액션")).toBeTruthy();
  });

  it("renders Sponte operational cards for hypotheses, improvements, experiments, and verdicts", () => {
    renderWithRouter("/engines/sponte");
    const panel = screen.getByTestId("engine-detail-panel");
    const snapshot = screen.getByTestId("sponte-operational-snapshot");
    for (const label of ["누적 가설", "누적 개선", "가설풀", "실험 현황", "판정 결과"]) {
      expect(within(snapshot).getByText(label)).toBeTruthy();
    }
    expect(within(panel).getAllByText("누적 가설")).toHaveLength(1);
  });

  it("renders FDE as a design-specialized studio", () => {
    renderWithRouter("/engines/fde");
    const panel = screen.getByTestId("engine-detail-panel");
    expect(panel).toHaveAttribute("data-engine", "fde");
    expect(screen.getByText("FDE 디자인 스튜디오")).toBeTruthy();
    expect(screen.getByText("gido:fde:brainstorm")).toBeTruthy();
    expect(screen.getAllByText("Brainstorm Gate").length).toBeGreaterThan(0);
    expect(screen.getByText("디자인 프로토타입 목록")).toBeTruthy();
  });
});
