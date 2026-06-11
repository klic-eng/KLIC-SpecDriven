import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { SecurityPanel } from "./SecurityPanel";

vi.mock("@/hooks/useQualityDashboard", () => ({
  useQualityDashboard: vi.fn(() => ({ data: { total_requirements: 50, defect_rate: 3, quality_score: 82 } })),
}));
vi.mock("@/hooks/useQualityByCategory", () => ({
  useQualityByCategory: vi.fn(() => ({ data: { categories: [{ name: "Auth", spec_count: 5, violation_count: 2 }, { name: "API", spec_count: 3, violation_count: 1 }] } })),
}));
vi.mock("@/hooks/useCompliance", () => ({
  useCompliance: vi.fn(() => ({
    data: {
      overall_score: 85,
      checks: [],
      pii_findings: Array.from({ length: 7 }, (_, i) => ({ file: `file${i}.ts`, line: i + 1, type: "email", severity: "medium" as const })),
      deepfake_risk: { level: "low" as const, score: 0, factors: [] },
    },
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("SecurityPanel", () => {
  it("renders 3 KPI cards", () => {
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText("결함률")).toBeInTheDocument();
    expect(screen.getByText("위반 항목")).toBeInTheDocument();
    expect(screen.getByText("품질 점수")).toBeInTheDocument();
  });

  it("does not render zero-requirement defect rate as a measured score", async () => {
    const { useQualityDashboard } = await import("@/hooks/useQualityDashboard");
    vi.mocked(useQualityDashboard).mockReturnValueOnce({ data: { total_requirements: 0, defect_rate: 0, quality_score: 0 } } as never);

    render(React.createElement(SecurityPanel), { wrapper });

    expect(screen.getByText("결함률")).toBeInTheDocument();
    expect(screen.getAllByText("--").length).toBeGreaterThanOrEqual(2);
    expect(screen.queryByText("0.0")).not.toBeInTheDocument();
  });

  it("shows top 5 PII findings only", () => {
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText("file0.ts")).toBeInTheDocument();
    expect(screen.getByText("file4.ts")).toBeInTheDocument();
    expect(screen.queryByText("file5.ts")).not.toBeInTheDocument();
  });

  it("renders 전체 보기 link to /quality?tab=compliance", () => {
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByRole("link", { name: /전체 보기/ })).toHaveAttribute("href", "/quality?tab=compliance");
  });

  it("renders empty state when no findings", async () => {
    const { useCompliance } = await import("@/hooks/useCompliance");
    const { useQualityByCategory } = await import("@/hooks/useQualityByCategory");
    vi.mocked(useCompliance).mockReturnValueOnce({ data: { overall_score: 100, checks: [], pii_findings: [], deepfake_risk: { level: "low", score: 0, factors: [] } } } as never);
    vi.mocked(useQualityByCategory).mockReturnValueOnce({ data: { categories: [] } } as never);
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText(/보안 이슈가 없습니다/)).toBeInTheDocument();
  });
});
