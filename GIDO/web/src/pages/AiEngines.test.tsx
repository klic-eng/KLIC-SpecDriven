import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import AiEngines from "./AiEngines";

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/engines" element={<AiEngines />} />
        <Route path="/engines/:engine" element={<AiEngines />} />
      </Routes>
    </MemoryRouter>,
  );
}

const METRICS = ["Tokens", "Tasks", "Inferences", "Latency"] as const;
const GAUGES = ["Memory", "CPU", "Network"] as const;

describe("AiEngines view — full-shot", () => {
  it("renders view-root with data-view=engines", () => {
    renderWithRouter("/engines");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "engines");
  });

  it("renders page title", () => {
    renderWithRouter("/engines");
    expect(screen.getByText("AI Engines")).toBeTruthy();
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

  it("renders execution log with entries", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("execution-log")).toBeTruthy();
    const entries = screen.getAllByTestId("log-entry");
    expect(entries.length).toBeGreaterThan(0);
  });

  it("renders engine detail panel when engine param is present", () => {
    renderWithRouter("/engines/sponte");
    const panel = screen.getByTestId("engine-detail-panel");
    expect(panel).toHaveAttribute("data-engine", "sponte");
  });
});
