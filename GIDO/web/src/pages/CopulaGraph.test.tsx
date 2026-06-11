import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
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

function graphWithApiNode(): GraphResponse {
  return {
    nodes: [
      {
        id: "gido",
        label: "GIDO Root",
        node_type: "platform",
        confidence: "confirmed",
        confidence_score: 0.95,
        tier: "mvp",
        domain: "gido-system",
        community: "core",
        summary: "Root platform node",
        source: "Copula",
      },
      {
        id: "spec-auth",
        label: "Child Spec",
        node_type: "spec",
        confidence: "confirmed",
        confidence_score: 0.9,
        tier: "core",
        domain: "spec",
        community: "core",
        summary: "A connected spec",
        source: "Copula",
      },
    ],
    edges: [
      {
        id: "edge-1",
        source: "gido",
        target: "spec-auth",
        edge_type: "contains",
        confidence: "confirmed",
        confidence_score: 0.9,
        evidence: null,
      },
    ],
    communities: [
      { id: "core", label: "Core", node_count: 2, cohesion: 0.8, node_ids: ["gido", "spec-auth"] },
    ],
    health_score: 90,
    stats: {
      total_nodes: 2,
      total_edges: 1,
      total_communities: 1,
      nodes_by_type: { platform: 1, spec: 1 },
      edges_by_type: { contains: 1 },
    },
  };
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

  it("deletes the selected API node through inline confirmation", async () => {
    const confirmSpy = vi.spyOn(window, "confirm").mockImplementation(() => true);
    vi.mocked(copulaApi.graph).mockResolvedValue(graphWithApiNode());

    renderCopulaGraph();

    const graph = await screen.findByTestId("knowledge-graph-mock");
    await waitFor(() => {
      expect(within(graph).getByText("GIDO Root")).toBeInTheDocument();
    });
    expect(within(graph).getByText("Child Spec")).toBeInTheDocument();

    fireEvent.click(within(screen.getByTestId("copula-inspector")).getByTitle("삭제"));

    expect(screen.getByTestId("copula-delete-confirmation")).toHaveTextContent("GIDO Root");
    expect(confirmSpy).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "삭제 확인" }));

    await waitFor(() => {
      expect(within(graph).queryByText("GIDO Root")).toBeNull();
    });
    expect(within(graph).getByText("Child Spec")).toBeInTheDocument();
    expect(confirmSpy).not.toHaveBeenCalled();
  });
});
