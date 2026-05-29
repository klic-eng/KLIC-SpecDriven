import { describe, it, expect, beforeEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { GidoModeProvider, useGidoMode } from "./useGidoMode";

/**
 * T5-3 — useGidoMode 훅 + Context
 * fulfills: G-UIR-MODE-002, G-UIR-MODE-004, G-UIR-MODE-005
 */

describe("useGidoMode", () => {
  beforeEach(() => {
    localStorage.removeItem("gido-mode");
  });

  it("defaults to 'operator' mode", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    expect(result.current.mode).toBe("operator");
  });

  it("toggles to 'developer'", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    act(() => result.current.setMode("developer"));
    expect(result.current.mode).toBe("developer");
  });

  it("toggles back to 'operator'", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    act(() => result.current.setMode("developer"));
    act(() => result.current.setMode("operator"));
    expect(result.current.mode).toBe("operator");
  });

  it("persists mode to localStorage", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    act(() => result.current.setMode("developer"));
    expect(localStorage.getItem("gido-mode")).toBe("developer");
  });

  it("restores mode from localStorage on mount", () => {
    localStorage.setItem("gido-mode", "developer");
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    expect(result.current.mode).toBe("developer");
    localStorage.removeItem("gido-mode");
  });

  it("isOperator and isDeveloper helpers work", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });
    expect(result.current.isOperator).toBe(true);
    expect(result.current.isDeveloper).toBe(false);
    act(() => result.current.setMode("developer"));
    expect(result.current.isOperator).toBe(false);
    expect(result.current.isDeveloper).toBe(true);
  });
});
