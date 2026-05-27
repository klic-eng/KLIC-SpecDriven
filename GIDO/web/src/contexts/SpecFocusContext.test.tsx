import { describe, it, expect, beforeEach, vi } from "vitest";
import { fireEvent, render, renderHook, screen, act } from "@testing-library/react";
import { Link, MemoryRouter } from "react-router-dom";
import type { ReactNode } from "react";
import { SpecFocusProvider, useSpecFocus } from "./SpecFocusContext";

function createWrapper(initialPath = "/") {
  return function Wrapper({ children }: { children: ReactNode }) {
    return (
      <MemoryRouter initialEntries={[initialPath]}>
        <SpecFocusProvider>{children}</SpecFocusProvider>
      </MemoryRouter>
    );
  };
}

function FocusProbe() {
  const { focusedSpecId } = useSpecFocus();
  return (
    <>
      <div data-testid="focused-spec">{focusedSpecId ?? "none"}</div>
      <Link to="/workflow">Workflow</Link>
      <Link to="/specs/pay">Pay Spec</Link>
    </>
  );
}

describe("SpecFocusContext", () => {
  beforeEach(() => {
    sessionStorage.removeItem("gido_focus_spec");
  });

  it("defaults to null (no focus)", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    expect(result.current.focusedSpecId).toBeNull();
    expect(result.current.isFocused).toBe(false);
  });

  it("focusSpec sets the focused spec id", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    act(() => result.current.focusSpec("user-auth"));
    expect(result.current.focusedSpecId).toBe("user-auth");
    expect(result.current.isFocused).toBe(true);
  });

  it("focusSpec persists to sessionStorage", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    act(() => result.current.focusSpec("user-auth"));
    expect(sessionStorage.getItem("gido_focus_spec")).toBe("user-auth");
  });

  it("clearFocus resets to null", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    act(() => result.current.focusSpec("user-auth"));
    act(() => result.current.clearFocus());
    expect(result.current.focusedSpecId).toBeNull();
    expect(result.current.isFocused).toBe(false);
  });

  it("clearFocus removes from sessionStorage", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    act(() => result.current.focusSpec("user-auth"));
    act(() => result.current.clearFocus());
    expect(sessionStorage.getItem("gido_focus_spec")).toBeNull();
  });

  it("restores from URL ?spec= param on mount", () => {
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper("/?spec=api-security"),
    });
    expect(result.current.focusedSpecId).toBe("api-security");
    expect(result.current.isFocused).toBe(true);
  });

  it("restores from sessionStorage when no URL param", () => {
    sessionStorage.setItem("gido_focus_spec", "stored-spec");
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper(),
    });
    expect(result.current.focusedSpecId).toBe("stored-spec");
  });

  it("URL param takes precedence over sessionStorage", () => {
    sessionStorage.setItem("gido_focus_spec", "stored-spec");
    const { result } = renderHook(() => useSpecFocus(), {
      wrapper: createWrapper("/?spec=url-spec"),
    });
    expect(result.current.focusedSpecId).toBe("url-spec");
  });

  it("keeps the focused spec when navigating to a route without a spec param", () => {
    render(
      <MemoryRouter initialEntries={["/?spec=auth"]}>
        <SpecFocusProvider>
          <FocusProbe />
        </SpecFocusProvider>
      </MemoryRouter>,
    );

    expect(screen.getByTestId("focused-spec")).toHaveTextContent("auth");
    fireEvent.click(screen.getByRole("link", { name: "Workflow" }));
    expect(screen.getByTestId("focused-spec")).toHaveTextContent("auth");
  });

  it("updates the focused spec when navigating to a spec detail route", () => {
    render(
      <MemoryRouter initialEntries={["/"]}>
        <SpecFocusProvider>
          <FocusProbe />
        </SpecFocusProvider>
      </MemoryRouter>,
    );

    expect(screen.getByTestId("focused-spec")).toHaveTextContent("none");
    fireEvent.click(screen.getByRole("link", { name: "Pay Spec" }));
    expect(screen.getByTestId("focused-spec")).toHaveTextContent("pay");
  });

  it("throws when used outside SpecFocusProvider", () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    expect(() => renderHook(() => useSpecFocus())).toThrow(
      "useSpecFocus must be used within a SpecFocusProvider",
    );
    consoleError.mockRestore();
  });
});
