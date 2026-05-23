/**
 * useTheme Hook Tests
 *
 * Spec: dark-mode-fix, gido-ux-refactor T9-3
 * Requirements: G-SFR-DARK-002, G-SFR-DARK-003, G-DAR-TOKEN-004
 *
 * Updated for Context-based useTheme (T9-3 rewrite)
 */

import { renderHook, act } from "@testing-library/react";
import { describe, it, expect, beforeEach } from "vitest";
import { useTheme, ThemeProvider } from "./useTheme";

function wrapper({ children }: { children: React.ReactNode }) {
  return <ThemeProvider>{children}</ThemeProvider>;
}

describe("useTheme", () => {
  beforeEach(() => {
    localStorage.removeItem("gido-theme");
    document.documentElement.removeAttribute("data-theme");
  });

  describe("Theme Toggle", () => {
    it("should toggle from dark to light", () => {
      const { result } = renderHook(() => useTheme(), { wrapper });
      expect(result.current.theme).toBe("dark");

      act(() => result.current.toggle());
      expect(result.current.theme).toBe("light");
    });

    it("should toggle from light back to dark", () => {
      const { result } = renderHook(() => useTheme(), { wrapper });
      act(() => result.current.toggle());
      expect(result.current.theme).toBe("light");

      act(() => result.current.toggle());
      expect(result.current.theme).toBe("dark");
    });
  });

  describe("LocalStorage Persistence", () => {
    it("should save theme to localStorage on toggle", () => {
      const { result } = renderHook(() => useTheme(), { wrapper });
      act(() => result.current.toggle());
      expect(localStorage.getItem("gido-theme")).toBe("light");
    });

    it("should restore theme from localStorage on mount", () => {
      localStorage.setItem("gido-theme", "light");
      const { result } = renderHook(() => useTheme(), { wrapper });
      expect(result.current.theme).toBe("light");
    });
  });

  describe("data-theme attribute", () => {
    it("should set data-theme=dark by default", () => {
      renderHook(() => useTheme(), { wrapper });
      // useEffect runs after render
      expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    });

    it("should update data-theme to light on toggle", () => {
      const { result } = renderHook(() => useTheme(), { wrapper });
      act(() => result.current.toggle());
      expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    });
  });
});
