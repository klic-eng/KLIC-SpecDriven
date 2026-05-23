import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { GidoModeProvider } from "@/hooks/useGidoMode";
import { ModeToggle } from "./ModeToggle";

/**
 * T5-1/T5-2 — ModeToggle 컴포넌트
 * fulfills: G-UIR-MODE-001, G-UIR-MODE-005
 */

function renderToggle() {
  return render(
    <GidoModeProvider>
      <ModeToggle />
    </GidoModeProvider>,
  );
}

describe("ModeToggle", () => {
  it("renders with Operator/Developer options", () => {
    renderToggle();
    expect(screen.getByText("Operator")).toBeTruthy();
    expect(screen.getByText("Developer")).toBeTruthy();
  });

  it("defaults to Operator selected", () => {
    renderToggle();
    const btn = screen.getByTestId("mode-operator");
    expect(btn).toHaveAttribute("data-active", "true");
  });

  it("switches to Developer on click", async () => {
    renderToggle();
    const devBtn = screen.getByTestId("mode-developer");
    await userEvent.click(devBtn);
    expect(devBtn).toHaveAttribute("data-active", "true");
    expect(screen.getByTestId("mode-operator")).toHaveAttribute("data-active", "false");
  });

  it("persists to localStorage on toggle", async () => {
    renderToggle();
    await userEvent.click(screen.getByTestId("mode-developer"));
    expect(localStorage.getItem("gido-mode")).toBe("developer");
    localStorage.removeItem("gido-mode");
  });
});
