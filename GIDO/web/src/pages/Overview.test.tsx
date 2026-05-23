import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import Overview from "./Overview";

vi.mock("@/components/workflow/WorkflowStrip", () => ({
  WorkflowStrip: () => <div data-testid="workflow-strip-mock" />,
}));

describe("Overview page — full-shot", () => {
  it("renders view-root with data-view=overview", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "overview");
  });

  it("renders WorkflowStrip", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByTestId("workflow-strip-mock")).toBeTruthy();
  });

  it("renders KPI grid with 8 cards", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    const cards = screen.getAllByTestId("kpi-card");
    expect(cards).toHaveLength(8);
  });

  it("renders LineChart for Performance Over Time", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByText("Performance Over Time")).toBeTruthy();
  });

  it("renders 3 donut charts", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByText("By Status")).toBeTruthy();
    expect(screen.getByText("By Priority")).toBeTruthy();
    expect(screen.getByText("By Category")).toBeTruthy();
  });

  it("renders CircularProgress gauge", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByText("Overall Health")).toBeTruthy();
  });

  it("renders DataTable", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });

  it("renders RightSidebar with sections", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
    expect(screen.getByText("Recent Activity")).toBeTruthy();
    expect(screen.getByText("Quick Stats")).toBeTruthy();
  });

  it("renders page title", () => {
    render(
      <MemoryRouter>
        <Overview />
      </MemoryRouter>,
    );
    expect(screen.getByText("Operations Center")).toBeTruthy();
  });
});
