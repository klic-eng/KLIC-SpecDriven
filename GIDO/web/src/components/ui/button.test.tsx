import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { Button } from "./button";

/**
 * Phase 0 / T0-2 — shadcn Button
 * fulfills:
 *   - G-STR-COMP-001 (shadcn/ui 도입)
 *   - G-STR-COMP-002 (코드 직접 소유)
 *   - G-STR-COMP-003 (표준 컴포넌트 세트)
 */

describe("Button — shadcn primitive", () => {
  it("renders with default variant", () => {
    render(<Button>Click me</Button>);
    expect(screen.getByRole("button")).toHaveTextContent("Click me");
  });

  it("applies variant classes via class-variance-authority", () => {
    render(<Button variant="destructive">Delete</Button>);
    const btn = screen.getByRole("button", { name: "Delete" });
    expect(btn.className).toMatch(/destructive/);
  });

  it("supports asChild via Radix Slot", () => {
    render(
      <Button asChild>
        <a href="/x">Link</a>
      </Button>
    );
    const link = screen.getByRole("link", { name: "Link" });
    expect(link.tagName).toBe("A");
  });

  it("forwards data attributes for downstream a11y", () => {
    render(<Button data-testid="primary-btn">OK</Button>);
    expect(screen.getByTestId("primary-btn")).toBeInTheDocument();
  });

  it("respects disabled state", () => {
    render(<Button disabled>Stop</Button>);
    expect(screen.getByRole("button", { name: "Stop" })).toBeDisabled();
  });
});
