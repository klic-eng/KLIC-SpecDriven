import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import QualityCompliance from "./QualityCompliance";

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/quality" element={<QualityCompliance />} />
      </Routes>
    </MemoryRouter>,
  );
}

const TABS = ["Quality", "Compliance", "Gap Analysis", "Impact", "Sync Status"] as const;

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
    expect(screen.getByText("By Status")).toBeTruthy();
    expect(screen.getByText("By Priority")).toBeTruthy();
    expect(screen.getByText("By Category")).toBeTruthy();
  });

  it("renders page title", () => {
    renderWithRouter("/quality");
    expect(screen.getByText("Quality & Compliance")).toBeTruthy();
  });

  it("has tab triggers for Gap Analysis, Impact, Sync Status", () => {
    renderWithRouter("/quality");
    expect(screen.getByRole("tab", { name: "Gap Analysis" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "Impact" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "Sync Status" })).toBeTruthy();
  });
});
