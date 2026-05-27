import React from "react";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { act, renderHook, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter } from "react-router-dom";
import { useWorkflowTrigger } from "./useWorkflowTrigger";

vi.mock("@/api/client", () => ({
  fetchApi: vi.fn(),
}));

const mockNavigate = vi.fn();
vi.mock("react-router-dom", async () => {
  const actual = await vi.importActual<typeof import("react-router-dom")>("react-router-dom");
  return { ...actual, useNavigate: () => mockNavigate };
});

import { fetchApi } from "@/api/client";

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return React.createElement(
    QueryClientProvider,
    { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("useWorkflowTrigger", () => {
  beforeEach(() => {
    vi.mocked(fetchApi).mockReset();
    mockNavigate.mockReset();
  });

  it("calls fetchApi with POST /workflow/trigger", async () => {
    vi.mocked(fetchApi).mockResolvedValue({ success: true, message: "ok", redirect_url: null });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => result.current.mutate({ action: "start-impl", specId: "my-spec" }));
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(fetchApi).toHaveBeenCalledWith("/workflow/trigger", expect.objectContaining({ method: "POST" }));
  });

  it("navigates to redirect_url on success", async () => {
    vi.mocked(fetchApi).mockResolvedValue({ success: true, message: "ok", redirect_url: "/workflow/code-create" });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => result.current.mutate({ action: "approve", specId: "my-spec" }));
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(mockNavigate).toHaveBeenCalledWith("/workflow/code-create");
  });

  it("does not navigate when redirect_url is null", async () => {
    vi.mocked(fetchApi).mockResolvedValue({ success: true, message: "ok", redirect_url: null });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => result.current.mutate({ action: "start-impl", specId: "my-spec" }));
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(mockNavigate).not.toHaveBeenCalled();
  });
});
