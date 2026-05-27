import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { SyncStatusPanel } from "./SyncStatusPanel";

vi.mock("@/hooks/useSync", () => ({
  useSync: vi.fn(() => ({
    data: {
      implemented: [{ id: "r1" }, { id: "r2" }],
      missing: [{ id: "r3" }],
      orphans: [],
      status: { rate: 67 },
    },
    isLoading: false,
    isError: false,
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

describe("SyncStatusPanel", () => {
  it("renders 4 KPI cards", () => {
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText("동기화율")).toBeInTheDocument();
    expect(screen.getByText("구현됨")).toBeInTheDocument();
    expect(screen.getByText("미구현")).toBeInTheDocument();
    expect(screen.getByText("Orphan")).toBeInTheDocument();
  });

  it("renders SyncStatusTree when data is present", () => {
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText(/동기화 \(67\.0%\)/)).toBeInTheDocument();
  });

  it("renders empty state when syncResponse is undefined", async () => {
    const { useSync } = await import("@/hooks/useSync");
    vi.mocked(useSync).mockReturnValueOnce({ data: undefined, isLoading: false, isError: false } as never);
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText(/동기화 상태 데이터 없음/)).toBeInTheDocument();
  });
});
