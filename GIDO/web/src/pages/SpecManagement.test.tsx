import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes, useLocation } from "react-router-dom";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createSpec } from "@/api/specs";
import { newSpecRequirementsContent } from "@/lib/spec-template";
import SpecManagement from "./SpecManagement";

const specs = [
  {
    id: "auth",
    title: "Auth Spec",
    tier: "core",
    status: "draft",
    priority: "medium",
    created_at: "2026-05-01",
    updated_at: "2026-05-02",
    tags: ["security"],
    requirements: { total: 10, mvp: 4, core: 6, product: 0, rfp: 0 },
    quality_score: 72,
  },
  {
    id: "pay",
    title: "Pay Spec",
    tier: "mvp",
    status: "draft",
    priority: "high",
    created_at: "2026-05-03",
    updated_at: "2026-05-04",
    tags: ["finance"],
    requirements: { total: 5, mvp: 5, core: 0, product: 0, rfp: 0 },
    quality_score: 88,
  },
];

vi.mock("@/hooks/useSpecMetrics", () => ({
  useSpecMetrics: () => ({
    data: {
      total: 2,
      approved: 0,
      in_review: 0,
      draft: 2,
      closed: 0,
      compliance_rate: 67.5,
      quality_score: 80,
      tier_distribution: { mvp: 1, core: 1, product: 0, rfp: 0 },
    },
  }),
}));

vi.mock("@/hooks/useSpecs", () => ({
  useSpecs: () => ({ data: { specs, total: specs.length } }),
  useSpec: () => ({ data: { metadata: { version: "v2.0" } } }),
}));

vi.mock("@/api/specs", () => ({
  createSpec: vi.fn(),
}));

vi.mock("@/components/charts/DonutChart", () => ({
  DonutChart: ({ title }: { title: string }) => <div>{title}</div>,
}));

vi.mock("@/components/charts/LineChart", () => ({
  LineChart: ({ title }: { title: string }) => <div>{title}</div>,
}));

function LocationProbe() {
  const location = useLocation();
  return <div data-testid="location">{location.pathname + location.search}</div>;
}

function renderAt(path: string) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/specs" element={<><SpecManagement /><LocationProbe /></>} />
          <Route path="/specs/:id" element={<><SpecManagement /><LocationProbe /></>} />
          <Route path="/quality" element={<LocationProbe />} />
          <Route path="/workflow" element={<LocationProbe />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("SpecManagement", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(createSpec).mockReset();
  });

  it("creates starter requirements without task markers", () => {
    const content = newSpecRequirementsContent("Auth Spec");
    const marker = ["TO", "DO"].join("");

    expect(content).toContain("## 요구사항");
    expect(content).toContain("## 검증 기준");
    expect(content).toContain("EARS + RFC 2119");
    expect(content).not.toContain(marker);
  });

  it("syncs the default selected spec into the route", async () => {
    renderAt("/specs");

    await waitFor(() => expect(screen.getByTestId("location")).toHaveTextContent("/specs/auth"));
    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Auth Spec");
  });

  it("navigates to the selected spec and shows concrete actions", async () => {
    renderAt("/specs");

    await userEvent.click(screen.getAllByRole("link", { name: "열기" })[1]);

    expect(screen.getByTestId("location")).toHaveTextContent("/specs/pay");
    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Pay Spec");
    expect(screen.getByRole("link", { name: "워크플로우로 이동" })).toHaveAttribute("href", "/workflow?spec=pay");
    expect(screen.getByRole("link", { name: "갭 분석" })).toHaveAttribute("href", "/quality?tab=gap-analysis&spec=pay");
    expect(screen.getByRole("link", { name: "영향 분석" })).toHaveAttribute("href", "/quality?tab=impact&spec=pay");
  });

  it("opens a spec when the visible spec name is clicked", async () => {
    renderAt("/specs");

    await userEvent.click(screen.getByRole("link", { name: "Pay Spec" }));

    expect(screen.getByTestId("location")).toHaveTextContent("/specs/pay");
    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Pay Spec");
  });

  it("opens a spec when the action panel selector changes", async () => {
    renderAt("/specs");

    await userEvent.selectOptions(screen.getByLabelText("선택 스펙 변경"), "pay");

    expect(screen.getByTestId("location")).toHaveTextContent("/specs/pay");
    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Pay Spec");
  });

  it("does not expose unfinished import actions", () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);

    renderAt("/specs");

    expect(screen.queryByRole("button", { name: "가져오기" })).not.toBeInTheDocument();
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("shows spec creation failures inline instead of using browser alert", async () => {
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    const promptSpy = vi.spyOn(window, "prompt").mockImplementation(() => "unused");
    vi.mocked(createSpec).mockRejectedValueOnce(new Error("duplicate spec"));

    renderAt("/specs");

    await userEvent.click(screen.getByRole("button", { name: "+ 새 스펙 생성" }));
    await userEvent.type(screen.getByLabelText("새 스펙 ID"), "new-spec");
    await userEvent.type(screen.getByLabelText("새 스펙 제목"), "New Spec");
    await userEvent.click(screen.getByRole("button", { name: "생성" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("스펙 생성 실패: duplicate spec");
    expect(alertSpy).not.toHaveBeenCalled();
    expect(promptSpy).not.toHaveBeenCalled();
    expect(createSpec).toHaveBeenCalledWith({
      id: "new-spec",
      title: "New Spec",
      tier: "mvp",
      priority: "medium",
      tags: [],
      requirements_content: newSpecRequirementsContent("New Spec"),
    });
  });

  it("filters the spec table by search, tier, status, domain, and tag", async () => {
    renderAt("/specs");

    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("2 / 2개 표시");

    await userEvent.selectOptions(screen.getByLabelText("티어 필터"), "mvp");
    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("1 / 2개 표시");
    expect(screen.getByRole("link", { name: "Pay Spec" })).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: "Auth Spec" })).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "필터 해제" }));
    await userEvent.selectOptions(screen.getByLabelText("상태 필터"), "WARNING");
    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("1 / 2개 표시");
    expect(screen.getByRole("link", { name: "Auth Spec" })).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: "Pay Spec" })).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "필터 해제" }));
    await userEvent.selectOptions(screen.getByLabelText("도메인 필터"), "finance");
    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("1 / 2개 표시");
    expect(screen.getByRole("link", { name: "Pay Spec" })).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "필터 해제" }));
    await userEvent.selectOptions(screen.getByLabelText("태그 필터"), "security");
    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("1 / 2개 표시");
    expect(screen.getByRole("link", { name: "Auth Spec" })).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "필터 해제" }));
    await userEvent.type(screen.getByLabelText("스펙 이름, 설명, 태그 검색"), "pay");
    expect(screen.getByTestId("spec-filter-count")).toHaveTextContent("1 / 2개 표시");
    expect(screen.getByRole("link", { name: "Pay Spec" })).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: "Auth Spec" })).not.toBeInTheDocument();
  });

  it("uses the route parameter as the selected spec on direct entry", () => {
    renderAt("/specs/auth");

    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Auth Spec");
    expect(screen.getByRole("link", { name: "영향 분석" })).toHaveAttribute("href", "/quality?tab=impact&spec=auth");
  });

  it("uses the spec query parameter as the selected spec from focused navigation", () => {
    renderAt("/specs?spec=pay");

    expect(screen.getByTestId("location")).toHaveTextContent("/specs?spec=pay");
    expect(screen.getByTestId("spec-action-panel")).toHaveTextContent("Pay Spec");
    expect(screen.getByLabelText("선택 스펙 변경")).toHaveValue("pay");
  });
});
