import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { ImpactPanel } from "./ImpactPanel";

const useImpactMock = vi.fn((specId: string) => ({
  data: specId
    ? {
        spec_id: specId,
        affected_files: [{ path: "src/auth.ts", change_type: "modified", lines_changed: 12 }],
        dependencies: [{ from: "auth", to: "api", type: "imports" }],
        mermaid_diagram: "graph TD; A-->B;",
      }
    : undefined,
  isLoading: false,
}));

vi.mock("@/hooks/useSpecs", () => ({
  useSpecs: vi.fn(() => ({
    data: {
      specs: [
        { id: "auth", title: "Auth", tier: "mvp", status: "draft", priority: "high", tags: [], quality_score: 90, requirements: { total: 1 }, created_at: "", updated_at: "" },
        { id: "pay", title: "Pay", tier: "core", status: "draft", priority: "medium", tags: [], quality_score: 80, requirements: { total: 1 }, created_at: "", updated_at: "" },
      ],
      total: 2,
    },
    isLoading: false,
  })),
}));
vi.mock("@/hooks/useImpact", () => ({ useImpact: (specId: string) => useImpactMock(specId) }));
vi.mock("@/components/common/MermaidDiagram", () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid-diagram">{chart}</div>,
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children),
  );
}

function renderAt(path: string) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    React.createElement(QueryClientProvider, { client: qc },
      React.createElement(MemoryRouter, { initialEntries: [path] },
        React.createElement(ImpactPanel),
      ),
    ),
  );
}

describe("ImpactPanel", () => {
  it("uses first available spec as default", () => {
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByRole("combobox")).toHaveValue("auth");
    expect(useImpactMock).toHaveBeenCalledWith("auth");
  });

  it("changes selected spec and renders impact data", async () => {
    render(React.createElement(ImpactPanel), { wrapper });
    await userEvent.selectOptions(screen.getByRole("combobox"), "pay");
    expect(screen.getByRole("combobox")).toHaveValue("pay");
    expect(useImpactMock).toHaveBeenCalledWith("pay");
    expect(screen.getByText("src/auth.ts")).toBeInTheDocument();
    expect(screen.getByText("api")).toBeInTheDocument();
    expect(screen.getByTestId("mermaid-diagram")).toBeInTheDocument();
  });

  it("uses spec query parameter as initial selection", () => {
    renderAt("/quality?tab=impact&spec=pay");
    expect(screen.getByRole("combobox")).toHaveValue("pay");
    expect(useImpactMock).toHaveBeenCalledWith("pay");
  });

  it("renders mermaid empty state", async () => {
    useImpactMock.mockReturnValueOnce({ data: { spec_id: "auth", affected_files: [], dependencies: [], mermaid_diagram: " " }, isLoading: false });
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText(/의존성 다이어그램 미생성/)).toBeInTheDocument();
  });

  it("renders spec empty state", async () => {
    const { useSpecs } = await import("@/hooks/useSpecs");
    vi.mocked(useSpecs).mockReturnValueOnce({ data: { specs: [], total: 0 }, isLoading: false } as never);
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText(/분석할 스펙이 없습니다/)).toBeInTheDocument();
  });
});
