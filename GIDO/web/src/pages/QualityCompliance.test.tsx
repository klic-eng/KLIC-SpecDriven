import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import QualityCompliance from "./QualityCompliance";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderWithRouter(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/quality" element={<QualityCompliance />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

const TABS = ["품질", "컴플라이언스", "갭 분석", "영향도", "동기화 상태"] as const;

describe("QualityCompliance view — full-shot", () => {
  it("renders view-root with data-view=quality", () => {
    renderWithRouter("/quality");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });

  it("renders all 5 tab triggers", () => {
    renderWithRouter("/quality");
    for (const label of TABS) {
      expect(screen.getByRole("tab", { name: label })).toBeTruthy();
    }
  });

  it("renders QuickStats bar with 6 metrics", () => {
    renderWithRouter("/quality");
    const stats = screen.getAllByTestId("kpi-card");
    expect(stats).toHaveLength(6);
  });

  it("renders DataTable on Quality tab (default)", () => {
    renderWithRouter("/quality");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders 3 donut charts on Quality tab (default)", () => {
    renderWithRouter("/quality");
    expect(screen.getByText("상태별")).toBeTruthy();
    expect(screen.getByText("우선순위별")).toBeTruthy();
    expect(screen.getByText("카테고리별")).toBeTruthy();
  });

  it("renders page title", () => {
    renderWithRouter("/quality");
    expect(screen.getByText("품질 및 컴플라이언스")).toBeTruthy();
  });

  it("has tab triggers for Gap Analysis, Impact, Sync Status", () => {
    renderWithRouter("/quality");
    expect(screen.getByRole("tab", { name: "갭 분석" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "영향도" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "동기화 상태" })).toBeTruthy();
  });
});
