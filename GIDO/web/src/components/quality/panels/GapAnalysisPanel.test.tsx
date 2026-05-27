import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { GapAnalysisPanel } from "./GapAnalysisPanel";

const mockGap = {
  overall_rate: 75,
  status: { complete: 1, partial: 2, needs_work: 1 },
  specs: [
    { id: "auth", title: "Auth", match_rate: 80, implemented: 4, total: 5, missing_requirements: ["REQ-001", "REQ-002"] },
    { id: "pay", title: "Pay", match_rate: 50, implemented: 1, total: 2, missing_requirements: ["REQ-003"] },
  ],
};

vi.mock("@/hooks/useGap", () => ({
  useGap: vi.fn(() => ({ data: mockGap, isLoading: false, isError: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("GapAnalysisPanel", () => {
  it("renders 3 KPI cards", () => {
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText("전체 갭")).toBeInTheDocument();
    expect(screen.getByText("커버리지율")).toBeInTheDocument();
    expect(screen.getByText("미구현 수")).toBeInTheDocument();
  });

  it("renders missing requirements table with all rows", () => {
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText("REQ-001")).toBeInTheDocument();
    expect(screen.getByText("REQ-002")).toBeInTheDocument();
    expect(screen.getByText("REQ-003")).toBeInTheDocument();
  });

  it("renders all-pass state when overall_rate is 100", async () => {
    const { useGap } = await import("@/hooks/useGap");
    vi.mocked(useGap).mockReturnValueOnce({ data: { ...mockGap, overall_rate: 100, specs: [] }, isLoading: false, isError: false } as never);
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText(/모든 요구사항이 커버되었습니다/)).toBeInTheDocument();
  });

  it("renders error state when data is undefined", async () => {
    const { useGap } = await import("@/hooks/useGap");
    vi.mocked(useGap).mockReturnValueOnce({ data: undefined, isLoading: false, isError: false } as never);
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText(/갭 분석 데이터를 가져올 수 없습니다/)).toBeInTheDocument();
  });
});
