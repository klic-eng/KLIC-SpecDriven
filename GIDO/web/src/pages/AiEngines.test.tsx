import { afterEach, describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import AiEngines from "./AiEngines";

function renderWithRouter(path: string) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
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

function jsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    status: 200,
    json: () => Promise.resolve(body),
  } as Response);
}

describe("AiEngines view — full-shot", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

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

  it("does not render fallback engine metrics as real telemetry", () => {
    renderWithRouter("/engines");
    const metricsSection = screen.getByLabelText("Agent Metrics");

    for (const metric of METRICS) {
      const card = within(metricsSection).getByText(metric).closest("[data-testid='kpi-card']");
      expect(card).toBeTruthy();
      expect(within(card as HTMLElement).getByText("--")).toBeTruthy();
    }

    expect(within(metricsSection).queryByText("0")).toBeNull();
    expect(within(metricsSection).queryByText("0ms")).toBeNull();
  });

  it("renders knowledge graph", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("knowledge-graph")).toBeTruthy();
  });

  it("does not render synthetic engine status or graph topology when APIs are unavailable", async () => {
    renderWithRouter("/engines");

    expect(screen.getByTestId("engine-status-sponte")).toHaveTextContent("오프라인");
    expect(screen.getByTestId("engine-status-muse")).toHaveTextContent("오프라인");
    expect(screen.getByTestId("engine-status-copula")).toHaveTextContent("오프라인");
    expect(screen.getByTestId("engine-status-fde")).toHaveTextContent("오프라인");

    await waitFor(() => {
      expect(screen.getByTestId("knowledge-graph-api-unavailable")).toBeInTheDocument();
    });

    const graph = screen.getByTestId("knowledge-graph");
    expect(within(graph).queryByText("Orchestrator")).toBeNull();
    expect(within(graph).queryByText("Repo")).toBeNull();
    expect(within(graph).queryByText("Specs")).toBeNull();
  });

  it("renders 3 CircularProgress gauges for Memory, CPU, Network", () => {
    renderWithRouter("/engines");
    const gauges = screen.getAllByTestId("circular-progress");
    expect(gauges.length).toBeGreaterThanOrEqual(3);
    for (const gauge of GAUGES) {
      expect(screen.getByText(gauge)).toBeTruthy();
    }
  });

  it("does not render fallback resource gauges as zero percent", () => {
    renderWithRouter("/engines");
    const resourceSection = screen.getByLabelText("Resource Usage");

    for (const gauge of GAUGES) {
      expect(within(resourceSection).getByRole("img", { name: `${gauge} --` })).toBeTruthy();
    }

    expect(within(resourceSection).queryByText("0.0%")).toBeNull();
  });

  it("renders engine config form with model, temperature, max tokens", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("engine-config-form")).toBeTruthy();
    expect(screen.getByLabelText(/model/i)).toBeTruthy();
    expect(screen.getByLabelText(/temperature/i)).toBeTruthy();
    expect(screen.getByLabelText(/max tokens/i)).toBeTruthy();
  });

  it("saves engine config through the PUT API", async () => {
    const fetch = vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url === "/api/engines/config" && init?.method === "PUT") {
        return jsonResponse({
          success: true,
          message: "ok",
          config: {
            model: "claude-haiku-4-5",
            temperature: 1.2,
            max_tokens: 8192,
            autonomous_mode: false,
          },
        });
      }
      if (url === "/api/engines/config") {
        return jsonResponse({
          model: "claude-sonnet-4-6",
          temperature: 0.7,
          max_tokens: 4096,
          autonomous_mode: false,
        });
      }
      if (url === "/api/engines/status") return jsonResponse({ engines: [] });
      if (url === "/api/engines/metrics") return jsonResponse({ tokens: 0, tasks: 0, inferences: 0, latency_ms: 0 });
      if (url.startsWith("/api/engines/logs")) return jsonResponse({ entries: [], total: 0 });
      if (url === "/api/system/resources") {
        return jsonResponse({ cpu_percent: 0, memory_percent: 0, network_mbps: 0, uptime_seconds: 0, response_time_ms: 0 });
      }
      if (url === "/api/copula/graph") return jsonResponse({ nodes: [], edges: [], communities: [], health_score: 0, stats: { total_nodes: 0, total_edges: 0, total_communities: 0, nodes_by_type: {}, edges_by_type: {} } });
      return jsonResponse({});
    });
    vi.stubGlobal("fetch", fetch);

    renderWithRouter("/engines");

    fireEvent.change(screen.getByLabelText(/model/i), { target: { value: "claude-haiku-4-5" } });
    fireEvent.change(screen.getByLabelText(/temperature/i), { target: { value: "1.2" } });
    fireEvent.change(screen.getByLabelText(/max tokens/i), { target: { value: "8192" } });
    fireEvent.click(screen.getByRole("button", { name: "저장" }));

    await waitFor(() => {
      const putCall = fetch.mock.calls.find(([url, init]) => String(url) === "/api/engines/config" && init?.method === "PUT");
      expect(putCall).toBeTruthy();
      const body = JSON.parse(String(putCall?.[1]?.body));
      expect(body).toMatchObject({
        model: "claude-haiku-4-5",
        temperature: 1.2,
        max_tokens: 8192,
        autonomous_mode: false,
      });
    });
    await waitFor(() => expect(screen.getByText("저장됨")).toBeTruthy());
  });

  it("renders autonomous mode toggle", () => {
    renderWithRouter("/engines");
    expect(screen.getByTestId("autonomous-mode-toggle")).toBeTruthy();
  });

  it("persists autonomous mode changes through the config API", async () => {
    const fetch = vi.fn((input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url === "/api/engines/config" && init?.method === "PUT") {
        return jsonResponse({
          success: true,
          message: "ok",
          config: {
            model: "claude-sonnet-4-6",
            temperature: 0.7,
            max_tokens: 4096,
            autonomous_mode: true,
          },
        });
      }
      if (url === "/api/engines/config") {
        return jsonResponse({
          model: "claude-sonnet-4-6",
          temperature: 0.7,
          max_tokens: 4096,
          autonomous_mode: false,
        });
      }
      if (url === "/api/engines/status") return jsonResponse({ engines: [] });
      if (url === "/api/engines/metrics") return jsonResponse({ tokens: 0, tasks: 0, inferences: 0, latency_ms: 0 });
      if (url.startsWith("/api/engines/logs")) return jsonResponse({ entries: [], total: 0 });
      if (url === "/api/system/resources") {
        return jsonResponse({ cpu_percent: 0, memory_percent: 0, network_mbps: 0, uptime_seconds: 0, response_time_ms: 0 });
      }
      if (url === "/api/copula/graph") return jsonResponse({ nodes: [], edges: [], communities: [], health_score: 0, stats: { total_nodes: 0, total_edges: 0, total_communities: 0, nodes_by_type: {}, edges_by_type: {} } });
      return jsonResponse({});
    });
    vi.stubGlobal("fetch", fetch);

    renderWithRouter("/engines");

    const toggle = screen.getByRole("switch", { name: "자율 모드" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    fireEvent.click(toggle);

    await waitFor(() => {
      const putCall = fetch.mock.calls.find(([url, init]) => String(url) === "/api/engines/config" && init?.method === "PUT");
      expect(putCall).toBeTruthy();
      expect(JSON.parse(String(putCall?.[1]?.body))).toMatchObject({ autonomous_mode: true });
    });
    await waitFor(() => {
      expect(toggle).toHaveAttribute("aria-checked", "true");
      expect(screen.getByTestId("autonomous-mode-status")).toHaveTextContent("활성");
    });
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

  it("renders Sponte loop visualization in Sponte detail", async () => {
    renderWithRouter("/engines/sponte");
    const loop = screen.getByTestId("sponte-loop-visualization");
    expect(loop).toBeTruthy();
    const svgLoop = within(loop).getByTestId("sponte-svg-loop");
    const svg = within(loop).getByTestId("sponte-loop-svg");
    const statusPanel = within(loop).getByTestId("sponte-loop-status-panel");
    const telemetryCard = within(loop).getByTestId("sponte-loop-telemetry-card");
    const nodeStatsCard = within(loop).getByTestId("sponte-loop-node-stats-card");
    const statusBadge = within(loop).getByTestId("sponte-loop-status-badge");
    expect(within(loop).getByTestId("sponte-loop-layout").getAttribute("class")).toContain("md:grid-cols-[minmax(0,300px)_minmax(0,1fr)]");
    expect(svgLoop.getAttribute("class")).toContain("mx-auto");
    expect(svgLoop.getAttribute("class")).toContain("h-[300px]");
    expect(svgLoop.getAttribute("class")).toContain("w-[300px]");
    expect(svg.tagName.toLowerCase()).toBe("svg");
    expect(svg).toHaveAttribute("viewBox", "0 0 300 300");
    expect(statusPanel.getAttribute("class")).toContain("w-full");
    expect(statusPanel.getAttribute("class")).toContain("max-w-[252px]");
    expect(statusPanel.getAttribute("class")).toContain("justify-self-center");
    expect(statusPanel.getAttribute("class")).toContain("md:justify-self-end");
    expect(statusPanel.getAttribute("class")).not.toContain("md:justify-self-start");
    expect(statusPanel.getAttribute("class")).not.toContain("justify-self-stretch");
    expect(statusPanel.getAttribute("class")).not.toContain("md:w-[70%]");
    expect(statusPanel.getAttribute("class")).toContain("p-2");
    expect(statusPanel.getAttribute("class")).not.toContain("border");
    expect(statusPanel.getAttribute("class")).not.toContain("bg-");
    expect(telemetryCard.getAttribute("class")).toContain("p-2");
    expect(telemetryCard.getAttribute("class")).toContain("border");
    expect(telemetryCard.getAttribute("class")).not.toContain("bg-");
    expect(nodeStatsCard.getAttribute("class")).toContain("p-2");
    expect(nodeStatsCard.getAttribute("class")).toContain("border");
    expect(nodeStatsCard.getAttribute("class")).not.toContain("bg-");
    expect(statusBadge.style.backgroundColor).toBe("");
    await waitFor(() => {
      expect(within(loop).getAllByTestId(/sponte-flow-edge-/)).toHaveLength(6);
    });
    const centerLayer = within(loop).getByTestId("sponte-center-layer");
    expect(centerLayer.getAttribute("class")).toContain("top-[54%]");
    expect(within(loop).getByTestId("sponte-node-ratio")).toBeTruthy();
    expect(within(loop).getByTestId("sponte-node-corpus")).toBeTruthy();
    expect(within(loop).getByTestId("sponte-node-veritas")).toBeTruthy();
    expect(centerLayer).toBeTruthy();
    expect(within(loop).getByTestId("sponte-loop-status-panel")).toBeTruthy();
    expect(within(loop).getAllByText("Ratio").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Corpus").length).toBeGreaterThan(0);
    expect(within(loop).getAllByText("Veritas").length).toBeGreaterThan(0);
    expect(within(centerLayer).getByText("Sponte Loop")).toBeTruthy();
    expect(within(loop).queryByText("NEVER-STOP LOOP")).toBeNull();
    expect(within(loop).queryByText(/Cycle #/)).toBeNull();
    expect(within(loop).getByText("현재 사이클")).toBeTruthy();
    expect(within(loop).getByText("시작 시간")).toBeTruthy();
    expect(within(loop).getByText("경과 시간")).toBeTruthy();
    expect(within(loop).getByText("루프 상태")).toBeTruthy();
  });

  it("does not render fallback Sponte loop zeros as measured telemetry", () => {
    renderWithRouter("/engines/sponte");
    const loop = screen.getByTestId("sponte-loop-visualization");
    const nodeStats = within(loop).getByTestId("sponte-loop-node-stats-card");

    expect(within(loop).queryByText("#0")).toBeNull();
    expect(within(loop).queryByText("0m 00s")).toBeNull();
    expect(within(nodeStats).queryByText("+0")).toBeNull();
    expect(within(nodeStats).getAllByText("--").length).toBeGreaterThanOrEqual(6);
  });

  it("keeps Sponte operational cards and standard sections alongside the SVG loop", () => {
    renderWithRouter("/engines/sponte");
    const topGrid = screen.getByTestId("sponte-loop-and-activity");
    const loop = screen.getByTestId("sponte-loop-visualization");
    const activityPanel = within(topGrid).getByTestId("engine-activity-panel");
    const activityEntries = within(activityPanel).getByTestId("engine-activity-entries");

    expect(topGrid.getAttribute("class")).toContain("lg:grid-cols-[minmax(0,7fr)_minmax(0,3fr)]");
    expect(topGrid.getAttribute("class")).toContain("items-start");
    expect(within(topGrid).getByTestId("sponte-loop-visualization")).toBeTruthy();
    expect(activityPanel.getAttribute("class")).toContain("h-[340px]");
    expect(activityPanel.getAttribute("class")).not.toContain("h-full");
    expect(activityEntries.getAttribute("class")).toContain("space-y-2");
    expect(activityEntries.getAttribute("class")).not.toContain("grid");
    expect(activityEntries.getAttribute("class")).not.toContain("grid-cols-2");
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
