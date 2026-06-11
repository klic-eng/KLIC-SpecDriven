import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { afterEach, describe, expect, it, vi } from "vitest";
import WebAnalysis from "./WebAnalysis";

const mockNavigate = vi.fn();
const mockMutateAsync = vi.fn();
const mockStatusState = vi.hoisted(() => ({
  data: { selected_spec: "G-SPEC-AUTH-001", version: "v2.1.0", stage: "screen-analysis" },
}));

vi.mock("react-router-dom", async () => {
  const actual = await vi.importActual<typeof import("react-router-dom")>("react-router-dom");
  return { ...actual, useNavigate: () => mockNavigate };
});

vi.mock("@/components/web-analysis/panels/OverviewPanel", () => ({ OverviewPanel: () => <div>Overview panel</div> }));
vi.mock("@/components/web-analysis/panels/IaPanel", () => ({ IaPanel: () => <div>IA panel</div> }));
vi.mock("@/components/web-analysis/panels/ScreensPanel", () => ({ ScreensPanel: () => <div>Screens panel</div> }));
vi.mock("@/components/web-analysis/panels/WcagPanel", () => ({ WcagPanel: () => <div>WCAG panel</div> }));
vi.mock("@/components/web-analysis/panels/DesignSystemPanel", () => ({ DesignSystemPanel: () => <div>Design panel</div> }));
vi.mock("@/components/web-analysis/panels/UsabilityPanel", () => ({ UsabilityPanel: () => <div>Usability panel</div> }));
vi.mock("@/components/web-analysis/panels/IssuesPanel", () => ({ IssuesPanel: () => <div>Issues panel</div> }));
vi.mock("@/components/web-analysis/panels/ResponsivePanel", () => ({ ResponsivePanel: () => <div>Responsive panel</div> }));
vi.mock("@/components/web-analysis/panels/PrototypesPanel", () => ({ PrototypesPanel: () => <div>Prototypes panel</div> }));
vi.mock("@/components/web-analysis/panels/ReportPanel", () => ({ ReportPanel: () => <div>Report panel</div> }));

vi.mock("@/hooks/useWebAnalysis", () => ({
  useWebAnalysisStatus: () => ({ data: mockStatusState.data }),
  useStartWebAnalysis: () => ({ mutateAsync: mockMutateAsync, isPending: false }),
}));

function renderPage() {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter>
        <WebAnalysis />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("WebAnalysis page", () => {
  afterEach(() => {
    mockNavigate.mockReset();
    mockMutateAsync.mockReset();
    mockStatusState.data = { selected_spec: "G-SPEC-AUTH-001", version: "v2.1.0", stage: "screen-analysis" };
    vi.restoreAllMocks();
  });

  it("renders backend status context and default panel", () => {
    renderPage();
    expect(screen.getByText("G-SPEC-AUTH-001")).toBeInTheDocument();
    expect(screen.getByText("v2.1.0")).toBeInTheDocument();
    expect(screen.getByText("Overview panel")).toBeInTheDocument();
  });

  it("switches tabs to the report panel", () => {
    renderPage();
    fireEvent.click(screen.getByRole("button", { name: "리포트" }));
    expect(screen.getByText("Report panel")).toBeInTheDocument();
  });

  it("starts analysis through the backend mutation", async () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    const promptSpy = vi.spyOn(window, "prompt").mockImplementation(() => "unused");
    mockMutateAsync.mockResolvedValueOnce({ analysis_id: "web-analysis-current", status: "queued" });
    renderPage();

    fireEvent.click(screen.getByRole("button", { name: "+ 새 웹 분석" }));

    await waitFor(() => expect(mockMutateAsync).toHaveBeenCalledWith("G-SPEC-AUTH-001"));
    expect(screen.getByRole("status")).toHaveTextContent("web-analysis-current");
    expect(alertSpy).not.toHaveBeenCalled();
    expect(promptSpy).not.toHaveBeenCalled();
  });

  it("starts analysis from an inline spec id when status has no selected spec", async () => {
    const promptSpy = vi.spyOn(window, "prompt").mockImplementation(() => "unused");
    mockStatusState.data = { selected_spec: "", version: "", stage: "" };
    mockMutateAsync.mockResolvedValueOnce({ analysis_id: "manual-analysis", status: "queued" });
    renderPage();

    fireEvent.change(screen.getByLabelText("웹 분석 스펙 ID"), { target: { value: "manual-spec" } });
    fireEvent.click(screen.getByRole("button", { name: "+ 새 웹 분석" }));

    await waitFor(() => expect(mockMutateAsync).toHaveBeenCalledWith("manual-spec"));
    expect(screen.getByRole("status")).toHaveTextContent("manual-analysis");
    expect(promptSpy).not.toHaveBeenCalled();
  });

  it("shows analysis start failures inline", async () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    mockMutateAsync.mockRejectedValueOnce(new Error("backend unavailable"));
    renderPage();

    fireEvent.click(screen.getByRole("button", { name: "+ 새 웹 분석" }));

    await waitFor(() => expect(mockMutateAsync).toHaveBeenCalledWith("G-SPEC-AUTH-001"));
    expect(screen.getByRole("alert")).toHaveTextContent("웹 분석 시작에 실패했습니다. backend unavailable");
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("does not expose unfinished actions", () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    renderPage();

    expect(screen.queryByRole("button", { name: "분석 히스토리" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "분석 템플릿" })).not.toBeInTheDocument();
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("navigates to settings", () => {
    renderPage();
    fireEvent.click(screen.getByRole("button", { name: "자동 분석 설정" }));
    expect(mockNavigate).toHaveBeenCalledWith("/settings");
  });
});
