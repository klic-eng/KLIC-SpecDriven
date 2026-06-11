import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { QualityOverviewPanel } from "./QualityOverviewPanel";

vi.mock("@/hooks/useQualityDashboard", () => ({
  useQualityDashboard: vi.fn(() => ({ data: { total_requirements: 50, covered_requirements: 40, pass_rate: 85, compliance_rate: 90, quality_score: 82, defect_rate: 3 } })),
}));
vi.mock("@/hooks/useQualityByCategory", () => ({
  useQualityByCategory: vi.fn(() => ({ data: { categories: [{ name: "Auth", spec_count: 5, violation_count: 1 }] } })),
}));
vi.mock("@/hooks/useSpecMetrics", () => ({
  useSpecMetrics: vi.fn(() => ({ data: { approved: 10, in_review: 3, draft: 2, closed: 5, tier_distribution: { mvp: 5, core: 4, product: 2, rfp: 1 } } })),
}));
vi.mock("@/hooks/useSpecs", () => ({
  useSpecs: vi.fn(() => ({
    data: { specs: [{ id: "auth", title: "Auth", tier: "mvp", status: "approved", priority: "high", tags: ["security"], quality_score: 92, requirements: { total: 5 }, created_at: "", updated_at: "2h ago" }], total: 1 },
    isLoading: false,
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("QualityOverviewPanel", () => {
  // Page-level 4 KPIs moved to QualityCompliance.tsx (B-2 design).
  // Quality tab keeps 2 secondary KPIs: 커버됨 + 드리프트 점수.
  it("renders 2 secondary KPI cards", () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText("커버됨")).toBeInTheDocument();
    expect(screen.getByText("드리프트 점수")).toBeInTheDocument();
    // Primary KPIs are now on the page shell, not in this panel:
    expect(screen.queryByText("전체 요구사항")).not.toBeInTheDocument();
    expect(screen.queryByText("테스트 통과율")).not.toBeInTheDocument();
  });

  it("does not render zero-requirement drift as a measured score", async () => {
    const { useQualityDashboard } = await import("@/hooks/useQualityDashboard");
    vi.mocked(useQualityDashboard).mockReturnValueOnce({
      data: { total_requirements: 0, covered_requirements: 0, pass_rate: 0, compliance_rate: 100, quality_score: 0, defect_rate: 0 },
    } as never);

    render(React.createElement(QualityOverviewPanel), { wrapper });

    expect(screen.getByText("드리프트 점수")).toBeInTheDocument();
    expect(screen.getAllByText("--").length).toBeGreaterThanOrEqual(2);
    expect(screen.queryByText("0.0")).not.toBeInTheDocument();
  });

  it("renders 3 donut chart titles", () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText("상태별")).toBeInTheDocument();
    expect(screen.getByText("우선순위별")).toBeInTheDocument();
    expect(screen.getByText("카테고리별")).toBeInTheDocument();
  });

  it("renders spec table row from API data", () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText("auth")).toBeInTheDocument();
    expect(screen.getAllByText("Auth").length).toBeGreaterThan(0);
  });

  it("renders empty state when specs are empty", async () => {
    const { useSpecs } = await import("@/hooks/useSpecs");
    vi.mocked(useSpecs).mockReturnValueOnce({ data: { specs: [], total: 0 }, isLoading: false } as never);
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText(/표시할 스펙이 없습니다/)).toBeInTheDocument();
  });
});
