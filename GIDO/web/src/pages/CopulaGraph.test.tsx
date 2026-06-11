import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MemoryRouter } from "react-router-dom";
import { copulaApi, type GraphResponse } from "@/api/copula";
import { fetchApi } from "@/api/client";
import CopulaGraph from "./CopulaGraph";

vi.mock("@/api/copula", () => ({
  copulaApi: {
    graph: vi.fn(),
  },
}));

vi.mock("@/api/client", () => ({
  fetchApi: vi.fn(),
}));

vi.mock("@/components/copula/KnowledgeGraphView", () => ({
  default: ({ graph }: { graph: GraphResponse }) => (
    <div data-testid="knowledge-graph-mock">
      {graph.nodes.map((node) => (
        <span key={node.id}>{node.label}</span>
      ))}
    </div>
  ),
}));

vi.mock("@/components/copula/AddNodeModal", () => ({
  default: () => null,
}));

vi.mock("@/components/copula/AICopilotPanel", () => ({
  default: () => null,
}));

function renderCopulaGraph() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={queryClient}>
      <MemoryRouter>
        <CopulaGraph />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("CopulaGraph", () => {
  beforeEach(() => {
    vi.mocked(copulaApi.graph).mockReset();
    vi.mocked(fetchApi).mockReset();
    vi.mocked(fetchApi).mockResolvedValue({ clusters: [] });
  });

  it("does not render the synthetic auth fallback graph when the API is unavailable", async () => {
    vi.mocked(copulaApi.graph).mockRejectedValue(new Error("graph unavailable"));

    renderCopulaGraph();

    await waitFor(() => {
      expect(screen.getByTestId("copula-api-unavailable")).toBeInTheDocument();
    });

    const graph = screen.getByTestId("knowledge-graph-mock");
    expect(within(graph).queryByText("AUTH Spec")).toBeNull();
    expect(within(graph).queryByText("Login Requirement")).toBeNull();
    expect(within(graph).queryByText("auth.service.ts")).toBeNull();
    expect(within(graph).getByText("GIDO 플러그인 스킬")).toBeInTheDocument();
  });
});
