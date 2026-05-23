import { describe, it, expect, beforeEach } from "vitest";
import { render, screen, act } from "@testing-library/react";
import { ThemeProvider, useTheme } from "@/hooks/useTheme";

/**
 * T9-3 — 라이트 모드 (System 레이어 재정의)
 * fulfills: G-DAR-TOKEN-004
 */

function ThemeToggle() {
  const { theme, toggle } = useTheme();
  return (
    <button data-testid="theme-toggle" onClick={toggle}>
      {theme}
    </button>
  );
}

function renderWithTheme() {
  return render(
    <ThemeProvider>
      <ThemeToggle />
    </ThemeProvider>,
  );
}

describe("Light mode", () => {
  beforeEach(() => {
    localStorage.removeItem("gido-theme");
    document.documentElement.removeAttribute("data-theme");
  });

  it("defaults to dark theme", () => {
    renderWithTheme();
    const toggle = screen.getByTestId("theme-toggle");
    expect(toggle.textContent).toBe("dark");
  });

  it("toggles to light theme", () => {
    renderWithTheme();
    const toggle = screen.getByTestId("theme-toggle");
    act(() => toggle.click());
    expect(toggle.textContent).toBe("light");
  });

  it("applies data-theme attribute to document", () => {
    renderWithTheme();
    const toggle = screen.getByTestId("theme-toggle");
    act(() => toggle.click());
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
  });

  it("persists theme to localStorage", () => {
    renderWithTheme();
    const toggle = screen.getByTestId("theme-toggle");
    act(() => toggle.click());
    expect(localStorage.getItem("gido-theme")).toBe("light");
  });
});
