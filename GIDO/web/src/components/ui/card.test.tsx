import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { Card, CardHeader, CardTitle, CardContent, CardFooter } from "./card";

/**
 * Phase 0 / T0-2 — shadcn Card
 * fulfills:
 *   - G-STR-COMP-001 / G-STR-COMP-002 / G-STR-COMP-003
 *   - G-UIR-OV-001 (KPI Card 컨테이너 베이스)
 */

describe("Card — shadcn primitive", () => {
  it("renders Card with content slot", () => {
    render(
      <Card data-testid="card">
        <CardContent>Body</CardContent>
      </Card>
    );
    expect(screen.getByTestId("card")).toBeInTheDocument();
    expect(screen.getByText("Body")).toBeInTheDocument();
  });

  it("supports full Header → Content → Footer composition", () => {
    render(
      <Card>
        <CardHeader>
          <CardTitle>Stats</CardTitle>
        </CardHeader>
        <CardContent>1,234</CardContent>
        <CardFooter>+5%</CardFooter>
      </Card>
    );
    expect(screen.getByText("Stats")).toBeInTheDocument();
    expect(screen.getByText("1,234")).toBeInTheDocument();
    expect(screen.getByText("+5%")).toBeInTheDocument();
  });

  it("accepts custom className", () => {
    render(
      <Card className="kpi-card" data-testid="card">
        <CardContent>X</CardContent>
      </Card>
    );
    expect(screen.getByTestId("card").className).toMatch(/kpi-card/);
  });

  it("forwards ref via React.forwardRef", () => {
    let captured: HTMLDivElement | null = null;
    render(
      <Card ref={(el) => { captured = el; }}>
        <CardContent>X</CardContent>
      </Card>
    );
    expect(captured).not.toBeNull();
  });
});
