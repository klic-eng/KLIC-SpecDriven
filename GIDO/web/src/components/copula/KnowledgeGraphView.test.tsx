import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { CopulaEdge, CopulaNode, GraphResponse } from "@/api/copula";
import KnowledgeGraphView from "./KnowledgeGraphView";

function node(id: string, label: string, nodeType: string, overrides: Partial<CopulaNode> = {}): CopulaNode {
  return {
    id,
    label,
    node_type: nodeType,
    confidence: "Extracted",
    confidence_score: 0.9,
    tier: null,
    domain: "copula",
    community: "core",
    summary: label,
    source: "test",
    ...overrides,
  };
}

function edge(id: string, source: string, target: string, edgeType = "RelatedTo"): CopulaEdge {
  return {
    id,
    source,
    target,
    edge_type: edgeType,
    confidence: "Extracted",
    confidence_score: 0.9,
    evidence: null,
  };
}

function graph(nodes: CopulaNode[], edges: CopulaEdge[] = []): GraphResponse {
  return {
    nodes,
    edges,
    communities: [
      {
        id: "core",
        label: "Core",
        node_count: nodes.length,
        cohesion: 0.8,
        node_ids: nodes.map((item) => item.id),
      },
    ],
    health_score: 90,
    stats: {
      total_nodes: nodes.length,
      total_edges: edges.length,
      total_communities: 1,
      nodes_by_type: nodes.reduce<Record<string, number>>((acc, item) => {
        acc[item.node_type] = (acc[item.node_type] ?? 0) + 1;
        return acc;
      }, {}),
      edges_by_type: edges.reduce<Record<string, number>>((acc, item) => {
        acc[item.edge_type] = (acc[item.edge_type] ?? 0) + 1;
        return acc;
      }, {}),
    },
  };
}

const fallbackLikeGraph = graph([
  node("spec-auth", "G-SFR-AUTH-001 AUTH Spec", "spec"),
  node("code-auth", "auth.service.ts", "code"),
], [
  edge("spec-code", "spec-auth", "code-auth"),
]);

const backendEnumGraph = graph([
  node("spec-auth", "G-SFR-AUTH-001 AUTH Spec", "Spec"),
  node("spec-payment", "G-SFR-PAY-001 Payment Spec", "Spec"),
  node("spec-access", "G-ACC-WCAG-001 Accessibility Spec", "Spec"),
  node("muse-skill", "MUSE Skill Knowledge", "plugin"),
  node("gido-plugin-skills", "GIDO Plugin Skills", "plugin"),
  node("gido-plugin-group-sponte", "GIDO Sponte Plugin Skills", "plugin"),
  node("gido-plugin-skill-sponte-run", "GIDO Sponte / Run Skill", "plugin", { community: "gido-plugin-sponte" }),
  node("code-auth", "auth.service.ts", "Code"),
  node("rule-auth", "Auth Rule", "Rule"),
  node("test-payment", "payment.spec.ts", "Test"),
], [
  edge("spec-code", "spec-auth", "code-auth", "Implements"),
  edge("rule-spec", "rule-auth", "spec-auth", "RelatedTo"),
  edge("muse-skill-spec", "muse-skill", "spec-payment", "RelatedTo"),
  edge("plugin-group", "gido-plugin-skills", "gido-plugin-group-sponte", "Contains"),
  edge("plugin-skill", "gido-plugin-group-sponte", "gido-plugin-skill-sponte-run", "Contains"),
  edge("plugin-spec", "gido-plugin-skill-sponte-run", "spec-access", "RelatedTo"),
  edge("payment-test", "spec-payment", "test-payment", "ValidatedBy"),
]);

const perSpecNodes = Array.from({ length: 18 }, (_, index) => {
  const no = String(index + 1).padStart(3, "0");
  return node(`spec-per-${no}`, `G-PER-LAT-${no} Performance Spec`, "Spec");
});
const perCategoryGraph = graph(perSpecNodes);

describe("KnowledgeGraphView", () => {
  it("renders one G category hub per spec group and hides detailed satellites by default", async () => {
    const { container } = render(<KnowledgeGraphView graph={backendEnumGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(container.querySelector("svg[data-kg-owned='true']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='speccat:SFR']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='speccat:ACC']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='spec-auth']")).toBeNull();
      expect(container.querySelector("[data-kg-node-id='spec-payment']")).toBeNull();
      expect(container.querySelector("[data-kg-link-source='speccat:SFR'][data-kg-link-target='spec-auth']")).toBeNull();
      expect(container.querySelector("[data-kg-node-id='layer:rule']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='rule-auth']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='layer:rule'][data-kg-link-target='rule-auth']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='layer:rule'][data-kg-link-target='speccat:SFR']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='layer:gido-system']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='gido-plugin-skills']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='gido-plugin-group-sponte']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='gido-plugin-skill-sponte-run']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='layer:gido-system'][data-kg-link-target='gido-plugin-skills']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='gido-plugin-skills'][data-kg-link-target='gido-plugin-group-sponte']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='gido-plugin-group-sponte'][data-kg-link-target='gido-plugin-skill-sponte-run']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='layer:gido-system'][data-kg-link-target='speccat:ACC']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='muse-skill']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='layer:muse']")).toBeNull();
      expect(container.querySelector("[data-kg-link-source='layer:gido-system'][data-kg-link-target='muse-skill']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-link-source='layer:gido-system'][data-kg-link-target='speccat:SFR']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-id='speccat:SFR::code']")).toBeNull();
      expect(container.querySelector("[data-kg-node-id='code-auth']")).toBeInTheDocument();
      const legend = container.querySelector("[data-testid='copula-knowledge-category-legend']") as HTMLElement | null;
      expect(legend).toHaveTextContent("G-SFR = 기능 요구사항");
      expect(legend).toHaveTextContent("G-ACC = 접근성");
      expect(legend).toHaveStyle({ display: "grid", gridAutoFlow: "column", overflowX: "auto" });
      expect(legend?.style.gridTemplateRows).toBe("repeat(3, minmax(0, auto))");
      expect((container.querySelector("[data-kg-node-id='rule-auth']") as HTMLElement | null)?.style.display).toBe("none");
      expect((container.querySelector("[data-kg-node-id='code-auth']") as HTMLElement | null)?.style.display).toBe("none");
      expect((container.querySelector("[data-kg-node-id='gido-plugin-skills']") as HTMLElement | null)?.style.display).toBe("none");
      expect((container.querySelector("[data-kg-node-id='gido-plugin-group-sponte']") as HTMLElement | null)?.style.display).toBe("none");
      expect((container.querySelector("[data-kg-node-id='gido-plugin-skill-sponte-run']") as HTMLElement | null)?.style.display).toBe("none");
    });
    expect(screen.getAllByText("G-SFR").length).toBeGreaterThan(0);
    expect(screen.getAllByText("G-ACC").length).toBeGreaterThan(0);
  });

  it("collapses all specs in a G category into one visible hub", async () => {
    const { container } = render(<KnowledgeGraphView graph={perCategoryGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(container.querySelector("[data-kg-node-id='speccat:PER']")).toBeInTheDocument();
      for (const spec of perSpecNodes) {
        expect(container.querySelector(`[data-kg-node-id='${spec.id}']`)).toBeNull();
        expect(container.querySelector(`[data-kg-link-source='speccat:PER'][data-kg-link-target='${spec.id}']`)).toBeNull();
      }
      expect(container.querySelectorAll("[data-kg-node-id^='spec-per-']")).toHaveLength(0);
      expect(container.querySelectorAll("[data-kg-link-source='speccat:PER'][data-kg-link-target^='spec-per-']")).toHaveLength(0);
    });
    expect(screen.getAllByText("18").length).toBeGreaterThan(0);
  });

  it("provides display toggles for labels, clusters, and animation", async () => {
    const { container } = render(<KnowledgeGraphView graph={backendEnumGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(screen.getByTestId("copula-knowledge-options")).toHaveTextContent("노드 레이블");
      expect(container.querySelector("[data-kg-node-label='true']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-edge-label='true']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-node-kind='satellite']")).toBeInTheDocument();
      expect(container.querySelector("[data-kg-flow-particle='true']")).toBeInTheDocument();
    });

    const nodeLabelToggle = screen.getByTestId("copula-knowledge-option-nodeLabels");
    const edgeLabelToggle = screen.getByTestId("copula-knowledge-option-edgeLabels");
    const clusterToggle = screen.getByTestId("copula-knowledge-option-clusters");
    const animationToggle = screen.getByTestId("copula-knowledge-option-animation");

    expect(clusterToggle).toHaveAttribute("aria-pressed", "false");
    expect(animationToggle).toHaveAttribute("aria-pressed", "false");
    expect((container.querySelector("[data-kg-node-kind='satellite']") as HTMLElement | null)?.style.display).toBe("none");
    expect((container.querySelector("[data-kg-link-kind='satellite']") as HTMLElement | null)?.style.display).toBe("none");
    expect((container.querySelector("[data-kg-flow-particle='true']") as HTMLElement | null)?.style.display).toBe("none");

    fireEvent.click(nodeLabelToggle);
    await waitFor(() => {
      expect(nodeLabelToggle).toHaveAttribute("aria-pressed", "false");
      expect(Array.from(container.querySelectorAll("[data-kg-node-label='true']")).every((el) => (el as HTMLElement).style.display === "none")).toBe(true);
    });

    fireEvent.click(edgeLabelToggle);
    await waitFor(() => {
      expect(edgeLabelToggle).toHaveAttribute("aria-pressed", "false");
      const edgeLabel = container.querySelector("[data-kg-edge-label='true']");
      expect((edgeLabel?.parentElement as HTMLElement | null)?.style.display).toBe("none");
    });

    fireEvent.click(clusterToggle);
    await waitFor(() => {
      expect(clusterToggle).toHaveAttribute("aria-pressed", "true");
      expect((container.querySelector("[data-kg-node-kind='satellite']") as HTMLElement | null)?.style.display).not.toBe("none");
      expect((container.querySelector("[data-kg-link-kind='satellite']") as HTMLElement | null)?.style.display).not.toBe("none");
    });

    fireEvent.click(animationToggle);
    await waitFor(() => {
      expect(animationToggle).toHaveAttribute("aria-pressed", "true");
      expect((container.querySelector("[data-kg-flow-particle='true']") as HTMLElement | null)?.style.display).not.toBe("none");
    });

    fireEvent.click(animationToggle);
    await waitFor(() => {
      expect(animationToggle).toHaveAttribute("aria-pressed", "false");
      expect((container.querySelector("[data-kg-flow-particle='true']") as HTMLElement | null)?.style.display).toBe("none");
    });
  });

  it("provides reference toolbar controls for pan, fit, center, zoom, and settings", async () => {
    const { container } = render(<KnowledgeGraphView graph={backendEnumGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(screen.getByTestId("copula-knowledge-toolbar")).toBeInTheDocument();
      expect(container.querySelector("svg[data-kg-owned='true']")).toBeInTheDocument();
    });

    const svg = container.querySelector("svg[data-kg-owned='true']") as SVGSVGElement;
    const pan = screen.getByTestId("copula-knowledge-toolbar-pan");
    const fit = screen.getByTestId("copula-knowledge-toolbar-fit");
    const center = screen.getByTestId("copula-knowledge-toolbar-center");
    const zoomIn = screen.getByTestId("copula-knowledge-toolbar-zoom-in");
    const zoomOut = screen.getByTestId("copula-knowledge-toolbar-zoom-out");
    const settings = screen.getByTestId("copula-knowledge-toolbar-settings");

    expect(pan).toHaveAttribute("aria-label", "손바닥 이동");
    expect(pan).toHaveAttribute("aria-pressed", "true");

    fireEvent.click(zoomIn);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.30"));

    fireEvent.click(zoomOut);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.00"));

    fireEvent.click(zoomIn);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.30"));
    fireEvent.click(fit);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.00"));

    fireEvent.click(zoomIn);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.30"));
    fireEvent.click(center);
    await waitFor(() => expect(svg).toHaveAttribute("data-kg-zoom-k", "1.00"));

    expect(screen.getByTestId("copula-knowledge-options")).toBeInTheDocument();
    fireEvent.click(settings);
    expect(settings).toHaveAttribute("aria-pressed", "false");
    expect(screen.queryByTestId("copula-knowledge-options")).toBeNull();
    fireEvent.click(settings);
    expect(settings).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("copula-knowledge-options")).toBeInTheDocument();
  });

  it("rebuilds the D3 graph when fallback data is replaced by API data", async () => {
    const { container, rerender } = render(<KnowledgeGraphView graph={fallbackLikeGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(container.querySelector("[data-kg-node-id='speccat:SFR']")).toBeInTheDocument();
    });

    rerender(<KnowledgeGraphView graph={backendEnumGraph} onSelect={() => {}} />);

    await waitFor(() => {
      expect(container.querySelectorAll("svg[data-kg-owned='true']")).toHaveLength(1);
      expect(container.querySelector("[data-kg-node-id='speccat:ACC']")).toBeInTheDocument();
    });
    expect(screen.getAllByText("G-ACC").length).toBeGreaterThan(0);
  });
});
