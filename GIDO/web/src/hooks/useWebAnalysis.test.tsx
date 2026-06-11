import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  fetchWebAnalysisDesignSystem,
  fetchWebAnalysisIa,
  fetchWebAnalysisIssues,
  fetchWebAnalysisResponsive,
  fetchWebAnalysisScreens,
  fetchWebAnalysisStatus,
  fetchWebAnalysisUsability,
  fetchWebAnalysisWcag,
} from "@/api/web-analysis";
import {
  useWebAnalysisDesignSystem,
  useWebAnalysisIa,
  useWebAnalysisIssues,
  useWebAnalysisResponsive,
  useWebAnalysisScreens,
  useWebAnalysisStatus,
  useWebAnalysisUsability,
  useWebAnalysisWcag,
} from "./useWebAnalysis";

vi.mock("@/api/web-analysis", () => ({
  fetchWebAnalysisStatus: vi.fn(),
  startWebAnalysis: vi.fn(),
  fetchWebAnalysisScreens: vi.fn(),
  fetchWebAnalysisWcag: vi.fn(),
  fetchWebAnalysisIa: vi.fn(),
  fetchWebAnalysisDesignSystem: vi.fn(),
  fetchWebAnalysisUsability: vi.fn(),
  fetchWebAnalysisResponsive: vi.fn(),
  fetchWebAnalysisIssues: vi.fn(),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return React.createElement(QueryClientProvider, { client: queryClient }, children);
}

describe("useWebAnalysis fallbacks", () => {
  beforeEach(() => {
    const error = new Error("web analysis API unavailable");
    vi.mocked(fetchWebAnalysisStatus).mockReset();
    vi.mocked(fetchWebAnalysisScreens).mockReset();
    vi.mocked(fetchWebAnalysisWcag).mockReset();
    vi.mocked(fetchWebAnalysisIa).mockReset();
    vi.mocked(fetchWebAnalysisDesignSystem).mockReset();
    vi.mocked(fetchWebAnalysisUsability).mockReset();
    vi.mocked(fetchWebAnalysisResponsive).mockReset();
    vi.mocked(fetchWebAnalysisIssues).mockReset();

    vi.mocked(fetchWebAnalysisStatus).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisScreens).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisWcag).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisIa).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisDesignSystem).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisUsability).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisResponsive).mockRejectedValue(error);
    vi.mocked(fetchWebAnalysisIssues).mockRejectedValue(error);
  });

  it("does not synthesize a completed analysis when backend data is unavailable", () => {
    const { result } = renderHook(() => ({
      status: useWebAnalysisStatus(),
      screens: useWebAnalysisScreens(),
      wcag: useWebAnalysisWcag(),
      ia: useWebAnalysisIa(),
      design: useWebAnalysisDesignSystem(),
      usability: useWebAnalysisUsability(),
      responsive: useWebAnalysisResponsive(),
      issues: useWebAnalysisIssues(),
    }), { wrapper });

    expect(result.current.status.data).toMatchObject({ selected_spec: "", version: "", stage: "", steps: [] });
    expect(result.current.screens.data).toEqual({ screens: [] });
    expect(result.current.wcag.data).toEqual({ total: 0, passed: 0, partial: 0, failed: 0, levels: {} });
    expect(result.current.ia.data).toEqual({ tree: { name: "-", children: [] }, depth: 0, page_count: 0 });
    expect(result.current.design.data).toEqual({ consistency_score: 0, checks: [] });
    expect(result.current.usability.data).toEqual({ scores: {} });
    expect(result.current.responsive.data).toEqual({
      desktop: { width: 0, status: "unknown" },
      tablet: { width: 0, status: "unknown" },
      mobile: { width: 0, status: "unknown" },
    });
    expect(result.current.issues.data).toEqual({ issues: [] });
  });
});
