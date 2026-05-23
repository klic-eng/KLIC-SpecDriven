import { describe, it, expect, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { GidoModeProvider, useGidoMode } from "@/hooks/useGidoMode";
import userEvent from "@testing-library/user-event";
import { ModeAwareKpiCard } from "./ModeAwareKpiCard";

/**
 * T5-4 — 모드별 위젯 적응
 * fulfills: G-UIR-MODE-003
 */

function ModeToggleTrigger() {
  const { mode, setMode } = useGidoMode();
  return (
    <button
      data-testid="mode-toggle-trigger"
      onClick={() => setMode(mode === "operator" ? "developer" : "operator")}
    >
      Toggle
    </button>
  );
}

describe("ModeAwareKpiCard", () => {
  beforeEach(() => {
    localStorage.removeItem("gido-mode");
  });

  it("renders KPI card with value", () => {
    render(
      <GidoModeProvider>
        <ModeAwareKpiCard label="TDD Pass Rate" value="94%" />
      </GidoModeProvider>,
    );
    expect(screen.getByText("TDD Pass Rate")).toBeTruthy();
    expect(screen.getByText("94%")).toBeTruthy();
  });

  it("shows operator summary view by default", () => {
    render(
      <GidoModeProvider>
        <ModeAwareKpiCard label="Test" value="100%" />
      </GidoModeProvider>,
    );
    const card = screen.getByTestId("mode-aware-kpi");
    expect(card).toHaveAttribute("data-mode", "operator");
  });

  it("switches to developer detail view on mode change", async () => {
    render(
      <GidoModeProvider>
        <ModeToggleTrigger />
        <ModeAwareKpiCard label="Test" value="100%" />
      </GidoModeProvider>,
    );
    const toggle = screen.getByTestId("mode-toggle-trigger");
    await userEvent.click(toggle);
    const card = screen.getByTestId("mode-aware-kpi");
    expect(card).toHaveAttribute("data-mode", "developer");
    expect(screen.getByText("Detail")).toBeTruthy();
  });

  it("hides detail badge in operator mode", () => {
    render(
      <GidoModeProvider>
        <ModeAwareKpiCard label="Test" value="100%" />
      </GidoModeProvider>,
    );
    expect(screen.queryByText("Detail")).toBeNull();
  });
});
