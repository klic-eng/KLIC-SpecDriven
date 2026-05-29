import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { copulaApi } from "@/api/copula";
import type { CopulaNode } from "@/api/copula";
import AICopilotPanel from "./AICopilotPanel";

vi.mock("@/api/copula", () => ({
  copulaApi: {
    generateWithAi: vi.fn(),
  },
}));

const nodes: CopulaNode[] = [
  {
    id: "spec-auth",
    label: "G-SFR-AUTH-001",
    node_type: "Spec",
    confidence: "Extracted",
    confidence_score: 1,
    tier: "core",
    domain: "Auth",
    community: "auth",
    summary: "Auth spec",
    source: "test",
  },
];

describe("AICopilotPanel", () => {
  beforeEach(() => {
    vi.mocked(copulaApi.generateWithAi).mockReset();
  });

  it("calls the Copula AI backend and returns persisted graph assets", async () => {
    const onGenerate = vi.fn();
    vi.mocked(copulaApi.generateWithAi).mockResolvedValue({
      success: true,
      message: "ok",
      nodes: [
        {
          id: "gido://copula/ai/auth/spec",
          label: "Auth Spec",
          node_type: "Spec",
          confidence: "Inferred",
          confidence_score: 0.88,
          tier: "core",
          domain: "Copula AI",
          community: null,
          summary: "Generated spec",
          source: "copula-ai",
        },
      ],
      edges: [
        {
          id: "gido://copula/ai/auth/edge",
          source: "spec-auth",
          target: "gido://copula/ai/auth/spec",
          edge_type: "RelatedTo",
          confidence: "Inferred",
          confidence_score: 0.74,
          evidence: "Copula AI selected graph anchor",
        },
      ],
    });

    render(<AICopilotPanel nodes={nodes} edges={[]} onGenerate={onGenerate} />);
    fireEvent.change(screen.getByPlaceholderText("확장할 스펙이나 개발 시나리오를 설명하세요..."), {
      target: { value: "스폰테 연계정보를 지식그래프에 붙여줘" },
    });
    fireEvent.click(screen.getByRole("button", { name: /Copula 자율 노드 생성/ }));

    await waitFor(() => {
      expect(copulaApi.generateWithAi).toHaveBeenCalledWith({
        prompt: "스폰테 연계정보를 지식그래프에 붙여줘",
        anchor_node_id: "spec-auth",
      });
      expect(onGenerate).toHaveBeenCalledWith({
        nodes: expect.arrayContaining([expect.objectContaining({ source: "copula-ai" })]),
        edges: expect.arrayContaining([expect.objectContaining({ source: "spec-auth" })]),
      });
    });
    expect(screen.getByText("Copula 엔진: 지식 그래프 연동 완료")).toBeInTheDocument();
  });

  it("shows an error when the Copula AI backend fails", async () => {
    vi.mocked(copulaApi.generateWithAi).mockRejectedValue(new Error("backend down"));

    render(<AICopilotPanel nodes={nodes} edges={[]} onGenerate={() => {}} />);
    fireEvent.change(screen.getByPlaceholderText("확장할 스펙이나 개발 시나리오를 설명하세요..."), {
      target: { value: "연동 실패 케이스" },
    });
    fireEvent.click(screen.getByRole("button", { name: /Copula 자율 노드 생성/ }));

    await waitFor(() => {
      expect(screen.getByRole("alert")).toHaveTextContent("backend down");
    });
    expect(screen.getByText("Copula 엔진 API 호출 실패")).toBeInTheDocument();
  });
});
