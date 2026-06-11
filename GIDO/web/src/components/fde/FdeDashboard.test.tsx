import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FdeDashboard } from "./FdeDashboard";
import type { EngineDashboardResponse } from "@/api/engines";

const DASHBOARD: EngineDashboardResponse = {
  id: "fde",
  name: "FDE",
  description: "FDE dashboard",
  status: "running",
  uptime_seconds: 1,
  last_activity: "2026-05-16T04:02:16Z",
  headline_metrics: [
    { label: "프로토타입", value: "1", detail: "작업 디렉토리", tone: "primary" },
    { label: "Variant", value: "1", detail: "디자인 대안", tone: "success" },
    { label: "Brief", value: "1", detail: "요구/의도 문서", tone: "warning" },
    { label: "Ready", value: "1", detail: "index.html", tone: "accent" },
  ],
  stages: [
    { name: "Brief", status: "active", progress: 100, detail: "1개 브리프" },
    { name: "Generate", status: "active", progress: 80, detail: "1개 variant" },
    { name: "Preview", status: "active", progress: 70, detail: "1개 실행 가능" },
  ],
  assets: [],
  activity: [],
  recommendations: [],
};

function jsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

function renderDashboard(dashboard: EngineDashboardResponse = DASHBOARD) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

  return render(
    <QueryClientProvider client={queryClient}>
      <MemoryRouter>
        <FdeDashboard dashboard={dashboard} statusLabel="활성" />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("FdeDashboard backend wiring", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("renders backend prototype preview urls and user-facing action panels", async () => {
    const fetch = vi.fn((input: RequestInfo | URL) => {
      const url = String(input);
      if (url === "/api/fde/prototypes") {
        return jsonResponse({
          prototypes: [
            {
              name: "demo",
              variants: [{ id: "variant-a", has_index: true, preview_url: "/.gido/prototypes/demo/variant-a/index.html" }],
              briefs: ["BRIEF.md"],
              variant_count: 1,
              brief_count: 1,
            },
          ],
          total: 1,
          prototypes_dir: "/tmp/.gido/prototypes",
        });
      }
      if (url === "/api/engines/config") {
        return jsonResponse({ model: "claude-sonnet-4-6", temperature: 0.7, max_tokens: 4096, autonomous_mode: false });
      }
      if (url === "/api/engines/logs?limit=20&engine=fde") {
        return jsonResponse({ entries: [{ timestamp: "2026-05-24T00:29:18Z", level: "info", message: "FDE generated demo" }], total: 1 });
      }
      if (url === "/api/fde/prototypes/demo/export") {
        return jsonResponse({ name: "demo", ready: true, briefs: ["BRIEF.md"], variants: [], files: ["variant-a/index.html"], message: "export ok" });
      }
      if (url === "/api/fde/prototypes/demo/tokens") {
        return jsonResponse({ name: "demo", source: "generated-default", tokens: { colors: { primary: "#6366F1" } } });
      }
      if (url === "/api/fde/prototypes/demo/share") {
        return jsonResponse({ name: "demo", ready: true, url: "/.gido/prototypes/demo/variant-a/index.html", message: "share ok" });
      }
      return jsonResponse({});
    });
    vi.stubGlobal("fetch", fetch);

    renderDashboard();

    await waitFor(() => expect(screen.getAllByText("demo").length).toBeGreaterThan(0));
    expect(screen.getByTitle("demo variant-a preview")).toHaveAttribute("src", "/.gido/prototypes/demo/variant-a/index.html");

    fireEvent.click(screen.getByRole("button", { name: /엔진 로그/ }));
    await waitFor(() => expect(screen.getByText("FDE generated demo")).toBeTruthy());
    expect(screen.queryByText("API.")).toBeNull();
    expect(screen.queryByText("FDE 엔진 로그 API")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "코드 내보내기" }));
    await waitFor(() => expect(screen.getByText(/export ok/)).toBeTruthy());

    fireEvent.click(screen.getByRole("button", { name: "공유 링크" }));
    await waitFor(() => expect(screen.getByText("프리뷰 링크 열기")).toBeTruthy());
  });

  it("does not invent a gate rate when variants are unavailable", async () => {
    vi.stubGlobal("fetch", vi.fn(() => jsonResponse({ prototypes: [], total: 0, prototypes_dir: "/tmp/.gido/prototypes" })));

    renderDashboard({ ...DASHBOARD, headline_metrics: [], stages: [] });

    const gateCard = screen.getByText("Gate 통과율").closest("div");
    expect(gateCard).toBeTruthy();
    expect(within(gateCard as HTMLElement).getByText("--")).toBeTruthy();
    await waitFor(() => expect(screen.getByText("프리뷰 가능한 FDE 프로토타입이 없습니다")).toBeTruthy());
    expect(screen.getByText("실행 가능한 variant가 생성되면 여기에 프리뷰가 표시됩니다.")).toBeTruthy();
    expect(screen.queryByText(/\/api\/fde\/prototypes/)).toBeNull();
    expect(screen.queryByText("36%")).toBeNull();
  });

  it("does not render a synthetic SaaS preview when a variant has no preview url", async () => {
    const fetch = vi.fn((input: RequestInfo | URL) => {
      const url = String(input);
      if (url === "/api/fde/prototypes") {
        return jsonResponse({
          prototypes: [
            {
              name: "draft",
              variants: [{ id: "variant-a", has_index: false, preview_url: null }],
              briefs: ["BRIEF.md"],
              variant_count: 1,
              brief_count: 1,
            },
          ],
          total: 1,
          prototypes_dir: "/tmp/.gido/prototypes",
        });
      }
      if (url === "/api/engines/config") {
        return jsonResponse({ model: "claude-sonnet-4-6", temperature: 0.7, max_tokens: 4096, autonomous_mode: false });
      }
      if (url === "/api/engines/logs?limit=20&engine=fde") {
        return jsonResponse({ entries: [], total: 0 });
      }
      return jsonResponse({});
    });
    vi.stubGlobal("fetch", fetch);

    renderDashboard();

    await waitFor(() => expect(screen.getByTestId("fde-preview-unavailable")).toBeTruthy());
    expect(screen.getByText("프리뷰 산출물이 없습니다")).toBeTruthy();
    expect(screen.queryByText("Total Revenue")).toBeNull();
    expect(screen.queryByText("$12,345")).toBeNull();
    expect(screen.queryByText("Conversion Rate")).toBeNull();
    expect(screen.queryByText("2.45%")).toBeNull();
  });
});
