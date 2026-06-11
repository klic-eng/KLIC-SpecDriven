import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes, useLocation } from "react-router-dom";
import QualityCompliance from "./QualityCompliance";

const qualityHooks = vi.hoisted(() => ({
  useQualityDashboard: vi.fn(),
  useQualitySync: vi.fn(),
}));

vi.mock("@/components/quality/panels/QualityOverviewPanel", () => ({
  QualityOverviewPanel: () => <div data-testid="quality-overview-panel">quality panel</div>,
}));
vi.mock("@/components/quality/panels/CompliancePanel", () => ({
  CompliancePanel: () => <div data-testid="compliance-panel">compliance panel</div>,
}));
vi.mock("@/components/quality/panels/SecurityPanel", () => ({
  SecurityPanel: () => <div data-testid="security-panel">security panel</div>,
}));
vi.mock("@/components/quality/panels/GapAnalysisPanel", () => ({
  GapAnalysisPanel: () => <div data-testid="gap-analysis-panel">gap panel</div>,
}));
vi.mock("@/components/quality/panels/ImpactPanel", () => ({
  ImpactPanel: () => <div data-testid="impact-panel">impact panel</div>,
}));
vi.mock("@/components/quality/panels/SyncStatusPanel", () => ({
  SyncStatusPanel: () => <div data-testid="sync-status-panel">sync panel</div>,
}));
vi.mock("@/hooks/useQualityDashboard", () => ({
  useQualityDashboard: qualityHooks.useQualityDashboard,
  useQualitySync: qualityHooks.useQualitySync,
}));

function LocationProbe() {
  const location = useLocation();
  return <div data-testid="location">{location.pathname + location.search}</div>;
}

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/quality" element={<><QualityCompliance /><LocationProbe /></>} />
      </Routes>
    </MemoryRouter>,
  );
}

describe("QualityCompliance", () => {
  beforeEach(() => {
    qualityHooks.useQualityDashboard.mockReturnValue({
      data: {
        total_requirements: 50,
        covered_requirements: 40,
        pass_rate: 85,
        compliance_rate: 90,
        quality_score: 82,
        defect_rate: 3,
        quality_score_trend: 0,
        on_time_delivery: 0,
        satisfaction: 0,
        efficiency: 0,
      },
      isFallback: false,
    });
    qualityHooks.useQualitySync.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    });
  });

  it("renders view-root with data-view=quality", () => {
    renderWithRouter("/quality");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "quality");
  });

  it("shows 4 essential KPI cards on all tabs (B-2 page-level context)", () => {
    renderWithRouter("/quality?tab=compliance");
    const kpiRegion = screen.getByLabelText("전체 컨텍스트");
    expect(kpiRegion).toHaveTextContent("전체 요구사항");
    expect(kpiRegion).toHaveTextContent("테스트 통과율");
    expect(kpiRegion).toHaveTextContent("컴플라이언스");
    expect(kpiRegion).toHaveTextContent("품질 게이트");
  });

  it("does not render fallback quality score as a real gate failure", () => {
    qualityHooks.useQualityDashboard.mockReturnValueOnce({
      data: {
        total_requirements: 0,
        covered_requirements: 0,
        pass_rate: 0,
        compliance_rate: 0,
        quality_score: 0,
        defect_rate: 0,
        quality_score_trend: 0,
        on_time_delivery: 0,
        satisfaction: 0,
        efficiency: 0,
      },
      isFallback: true,
    });
    renderWithRouter("/quality");

    const kpiRegion = screen.getByLabelText("전체 컨텍스트");
    expect(within(kpiRegion).queryByText("실패")).toBeNull();
    expect(within(kpiRegion).getAllByText("--").length).toBeGreaterThanOrEqual(1);
  });

  it("does not render zero-requirement quality data as a real gate failure", () => {
    qualityHooks.useQualityDashboard.mockReturnValueOnce({
      data: {
        total_requirements: 0,
        covered_requirements: 0,
        pass_rate: 0,
        compliance_rate: 100,
        quality_score: 0,
        defect_rate: 0,
        quality_score_trend: 0,
        on_time_delivery: 0,
        satisfaction: 0,
        efficiency: 0,
      },
      isFallback: false,
    });
    renderWithRouter("/quality");

    const kpiRegion = screen.getByLabelText("전체 컨텍스트");
    expect(within(kpiRegion).queryByText("실패")).toBeNull();
    expect(within(kpiRegion).getAllByText("--").length).toBeGreaterThanOrEqual(2);
  });

  it("renders all 6 tab triggers", () => {
    renderWithRouter("/quality");
    for (const label of ["품질", "컴플라이언스", "보안", "갭 분석", "영향 분석", "동기화"]) {
      expect(screen.getByRole("tab", { name: label })).toBeInTheDocument();
    }
  });

  it("renders a manual Sync control instead of relying on automatic recalculation", () => {
    renderWithRouter("/quality");
    expect(screen.getByRole("button", { name: /sync/i })).toBeInTheDocument();
  });

  it.each([
    ["/quality", "quality-overview-panel"],
    ["/quality?tab=compliance", "compliance-panel"],
    ["/quality?tab=security", "security-panel"],
    ["/quality?tab=gap-analysis", "gap-analysis-panel"],
    ["/quality?tab=impact", "impact-panel"],
    ["/quality?tab=sync-status", "sync-status-panel"],
  ])("mounts panel for %s", (path, testId) => {
    renderWithRouter(path);
    expect(screen.getByTestId(testId)).toBeInTheDocument();
  });

  it("preserves the selected spec when changing tabs", async () => {
    renderWithRouter("/quality?tab=impact&spec=pay");

    await userEvent.click(screen.getByRole("tab", { name: "갭 분석" }));
    expect(screen.getByTestId("location")).toHaveTextContent("/quality?tab=gap-analysis&spec=pay");

    await userEvent.click(screen.getByRole("tab", { name: "품질" }));
    expect(screen.getByTestId("location")).toHaveTextContent("/quality?spec=pay");
  });
});
