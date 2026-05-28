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
    const svg = within(loop).getByTestId("sponte-loop-svg");
    const statusPanel = within(loop).getByTestId("sponte-loop-status-panel");
    expect(loop).toBeTruthy();
    expect(svg).toHaveAttribute("viewBox", "0 0 820 360");
    expect(statusPanel.closest("svg")).toBe(svg);
    expect(svg.querySelector("[data-testid='sponte-flow-layer']")?.compareDocumentPosition(svg.querySelector("[data-testid='sponte-node-layer']") as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(svg.querySelector("[data-testid='sponte-node-layer']")?.compareDocumentPosition(svg.querySelector("[data-testid='sponte-center-layer']") as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(svg.querySelector("[data-testid='sponte-center-layer']")?.compareDocumentPosition(svg.querySelector("[data-testid='sponte-status-layer']") as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(svg.querySelector("#sponteArrowHeadBlue path")).toHaveAttribute("fill", "#38bdf8");
    expect(svg.querySelector("#sponteArrowHeadGreen path")).toHaveAttribute("fill", "#22c55e");
    expect(svg.querySelector("#sponteArrowHeadPurple path")).toHaveAttribute("fill", "#a855f7");
    expect(within(loop).getAllByText("Ratio").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Corpus").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Veritas").length).toBeGreaterThan(0);
    expect(within(loop).getByText("NEVER-STOP LOOP")).toBeTruthy();
    expect(within(loop).getByText("현재 사이클")).toBeTruthy();
    expect(within(loop).getByText("시작 시간")).toBeTruthy();
    expect(within(loop).getByText("경과 시간")).toBeTruthy();
    expect(within(loop).getByText("루프 상태")).toBeTruthy();
  });

  it("keeps Sponte operational cards and standard sections alongside the SVG loop", () => {
    renderWithRouter("/engines/sponte");
    const topGrid = screen.getByTestId("sponte-loop-and-activity");
    const loop = screen.getByTestId("sponte-loop-visualization");

    expect(within(topGrid).getByTestId("sponte-loop-visualization")).toBeTruthy();
    expect(within(topGrid).getByTestId("engine-activity-panel")).toBeTruthy();
    expect(screen.queryByTestId("sponte-loop-activity-cards")).toBeNull();
    expect(within(loop).getByTestId("sponte-node-ratio")).toBeTruthy();
    expect(within(loop).getByTestId("sponte-node-corpus")).toBeTruthy();
    expect(within(loop).getByTestId("sponte-node-veritas")).toBeTruthy();
    expect(within(loop).getByTestId("sponte-loop-status-panel")).toBeTruthy();
    expect(screen.getByText("운영 파이프라인")).toBeTruthy();
    expect(screen.getAllByTestId("engine-activity-panel")).toHaveLength(1);
    expect(screen.getByText("운영 제안")).toBeTruthy();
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
