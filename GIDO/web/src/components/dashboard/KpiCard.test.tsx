import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { KpiCard } from "./KpiCard";

/**
 * T3-1 — KpiCard shadcn Card 래퍼
 * fulfills: G-UIR-OV-001, G-STR-COMP-003
 */

describe("KpiCard", () => {
  it("renders label and value", () => {
    render(<KpiCard label="Spec Coverage" value="87%" />);
    expect(screen.getByText("Spec Coverage")).toBeTruthy();
    expect(screen.getByText("87%")).toBeTruthy();
  });

  it("renders delta when provided", () => {
    render(<KpiCard label="TDD Pass Rate" value="94%" delta="+2.1%" />);
    expect(screen.getByText("+2.1%")).toBeTruthy();
  });

  it("does not render delta when omitted", () => {
    const { container } = render(<KpiCard label="Build Stability" value="99%" />);
    expect(container.querySelector("[data-delta]")).toBeNull();
  });

  it("applies kpi-card design tokens", () => {
    render(<KpiCard label="Compliance" value="100%" />);
    const card = screen.getByTestId("kpi-card");
    const style = getComputedStyle(card);
    expect(style.getPropertyValue("background-color")).toBeTruthy();
  });

  it("renders icon when provided", () => {
    render(<KpiCard label="Security Issues" value="0" icon="Shield" />);
    expect(screen.getByTestId("kpi-icon")).toBeTruthy();
  });

  it("renders positive delta with success variant", () => {
    render(<KpiCard label="TDD Pass Rate" value="94%" delta="+2.1%" />);
    const el = screen.getByText("+2.1%");
    expect(el.dataset.delta).toBe("positive");
  });

  it("renders negative delta with danger variant", () => {
    render(<KpiCard label="Drift" value="3" delta="-2" />);
    const el = screen.getByText("-2");
    expect(el.dataset.delta).toBe("negative");
  });

  it("renders sparkline SVG when sparkline prop provided", () => {
    const { container } = render(
      <KpiCard label="Trend" value="42" sparkline={[10, 20, 15, 30, 42]} />
    );
    expect(container.querySelector("[data-testid='kpi-sparkline']")).toBeTruthy();
  });

  it("does not render sparkline when omitted", () => {
    const { container } = render(<KpiCard label="NoSpark" value="42" />);
    expect(container.querySelector("[data-testid='kpi-sparkline']")).toBeNull();
  });

  it("renders trend arrow up", () => {
    render(<KpiCard label="Growth" value="42" trendArrow="up" />);
    expect(screen.getByTestId("trend-arrow-up")).toBeTruthy();
  });

  it("renders trend arrow down", () => {
    render(<KpiCard label="Drop" value="42" trendArrow="down" />);
    expect(screen.getByTestId("trend-arrow-down")).toBeTruthy();
  });

  it("renders trend arrow flat", () => {
    render(<KpiCard label="Stable" value="42" trendArrow="flat" />);
    expect(screen.getByTestId("trend-arrow-flat")).toBeTruthy();
  });

  it("does not render trend arrow when omitted", () => {
    const { container } = render(<KpiCard label="NoArrow" value="42" />);
    expect(container.querySelector("[data-testid^='trend-arrow']")).toBeNull();
  });
});
