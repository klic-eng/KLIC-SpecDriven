import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fetchEngineConfig } from "../api/engines";
import { useAutonomousMode } from "./useAutonomousMode";

vi.mock("../api/engines", () => ({
  fetchEngineConfig: vi.fn(),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return React.createElement(QueryClientProvider, { client: queryClient }, children);
}

describe("useAutonomousMode", () => {
  beforeEach(() => {
    vi.mocked(fetchEngineConfig).mockReset();
  });

  it("treats a fetched false autonomous mode value as real data", async () => {
    vi.mocked(fetchEngineConfig).mockResolvedValue({
      model: "claude-sonnet-4-6",
      temperature: 0.7,
      max_tokens: 4096,
      autonomous_mode: false,
    });

    const { result } = renderHook(() => useAutonomousMode(), { wrapper });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(result.current.data).toBe(false);
    expect(result.current.isFallback).toBe(false);
  });
});
