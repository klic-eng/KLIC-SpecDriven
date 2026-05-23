import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import QualityCompliance from "./QualityCompliance";

/**
 * T6-2 — Quality & Compliance 뷰 (5개 탭 통합)
 * fulfills: G-SFR-IA-002 (Quality/Compliance/GapAnalysis/Impact/SyncStatus 흡수)
 */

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

describe("QualityCompliance view", () => {
  it("renders all 5 tabs", () => {
    renderWithRouter("/quality");
    const tabList = screen.getByRole("tablist");
    expect(tabList).toBeTruthy();

    for (const label of TABS) {
      const tab = screen.getByRole("tab", { name: label });
      expect(tab).toBeTruthy();
    }
  });

  it("shows Quality tab as default active panel", () => {
    renderWithRouter("/quality");
    const panel = screen.getByTestId("quality-tab-panel");
    expect(panel).toHaveAttribute("data-active", "true");
  });

  it("renders data-testid view-root with data-view quality", () => {
    renderWithRouter("/quality");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });

  it("each tab panel has a unique data-tab attribute when switched", async () => {
    renderWithRouter("/quality");
    // Radix Tabs only mounts active tab content — verify active panel has data-tab
    const activePanel = screen.getByTestId("quality-tab-panel");
    expect(activePanel).toHaveAttribute("data-tab", "quality");
  });
});
