import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { CompliancePanel } from "./CompliancePanel";

const mockCompliance = {
  overall_score: 85,
  checks: [
    { id: "K-LAW-024", name: "PII 금지", status: "pass" as const, description: "주민번호 미입력" },
    { id: "K-LAW-020", name: "딥페이크 표시", status: "warning" as const, description: "표시 누락" },
    { id: "K-LAW-001", name: "고영향 AI", status: "fail" as const, description: "평가 미수행" },
  ],
  pii_findings: [{ file: "user.ts", line: 12, type: "email", severity: "medium" as const }],
  deepfake_risk: { level: "low" as const, score: 0.2, factors: ["no audio synthesis"] },
};

vi.mock("@/hooks/useCompliance", () => ({
  useCompliance: vi.fn(() => ({ data: mockCompliance, isLoading: false, isError: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("CompliancePanel", () => {
  it("renders overall_score with color tier >= 80", () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByTestId("compliance-overall-score")).toHaveTextContent("85.0");
    expect(screen.getByTestId("compliance-overall-score")).toHaveAttribute("data-tier", "good");
  });

  it("renders all check items with status badges", () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText("PII 금지")).toBeInTheDocument();
    expect(screen.getByText("딥페이크 표시")).toBeInTheDocument();
    expect(screen.getByText("고영향 AI")).toBeInTheDocument();
  });

  it("renders PII findings table and deepfake risk card", () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText("user.ts")).toBeInTheDocument();
    expect(screen.getByText(/딥페이크 리스크/)).toBeInTheDocument();
    expect(screen.getByText(/no audio synthesis/)).toBeInTheDocument();
  });

  it("renders empty state when data is undefined", async () => {
    const { useCompliance } = await import("@/hooks/useCompliance");
    vi.mocked(useCompliance).mockReturnValueOnce({ data: undefined, isLoading: false, isError: true } as never);
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText(/컴플라이언스 데이터를 가져올 수 없습니다/)).toBeInTheDocument();
  });

  it("renders score tiers", async () => {
    const { useCompliance } = await import("@/hooks/useCompliance");
    vi.mocked(useCompliance).mockReturnValueOnce({ data: { ...mockCompliance, overall_score: 65 }, isLoading: false, isError: false } as never);
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByTestId("compliance-overall-score")).toHaveAttribute("data-tier", "warning");
  });
});
