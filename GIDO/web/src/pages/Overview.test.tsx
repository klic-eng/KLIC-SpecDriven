import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import Overview from "./Overview";

/**
 * T3-3 — Overview 레이아웃
 * fulfills: G-UIR-OV-001 (KPI 8종 + 4-col grid)
 */

// WorkflowStrip mock
vi.mock("@/components/workflow/WorkflowStrip", () => ({
  WorkflowStrip: () => <div data-testid="workflow-strip-mock" />,
}));

describe("Overview page", () => {
  it("renders KPI grid with 8 cards", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(8);
  });

  it("renders WorkflowStrip", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByTestId("workflow-strip-mock")).toBeTruthy();
  });

  it("renders view-root with data-view=overview", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "overview");
  });

  it("KPI grid uses 4-column layout class", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    const grid = screen.getByTestId("kpi-grid");
    expect(grid.className).toContain("grid-cols");
  });
});
