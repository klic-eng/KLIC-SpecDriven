import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { EngineStatusWidget } from "./EngineStatusWidget";

/**
 * T7-1 — AI 엔진 상태 위젯 (Overview)
 * fulfills: G-UIR-OV-002
 */

const ENGINES = ["Sponte", "MUSE", "Copula", "FDE"] as const;

describe("EngineStatusWidget", () => {
  it("renders all 4 engine status items", () => {
    render(<EngineStatusWidget />);
    for (const name of ENGINES) {
      expect(screen.getByText(name)).toBeTruthy();
    }
  });

  it("each engine has a status indicator", () => {
    render(<EngineStatusWidget />);
    const indicators = screen.getAllByTestId(/engine-indicator-/);
    expect(indicators.length).toBe(4);
  });

  it("has a heading labeled 'AI Engines'", () => {
    render(<EngineStatusWidget />);
    expect(screen.getByText("AI Engines")).toBeTruthy();
  });

  it("wraps in a section with aria-label", () => {
    render(<EngineStatusWidget />);
    const section = screen.getByLabelText("AI Engine Status");
    expect(section).toBeTruthy();
  });
});
