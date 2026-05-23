import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { AiBadge } from "./AiBadge";

/**
 * T4-3 — AI 생성 콘텐츠 라벨
 * fulfills: G-COR-CONST-006, K-LAW_004
 */

describe("AiBadge", () => {
  it("renders 'AI' label text", () => {
    render(<AiBadge />);
    expect(screen.getByText(/AI/i)).toBeTruthy();
  });

  it("has aria-label for accessibility", () => {
    render(<AiBadge />);
    const badge = screen.getByTestId("ai-badge");
    expect(badge).toHaveAttribute("aria-label", "AI generated content");
  });

  it("renders with Sparkles icon", () => {
    render(<AiBadge />);
    expect(screen.getByTestId("ai-icon")).toBeTruthy();
  });

  it("accepts optional className prop", () => {
    render(<AiBadge className="ml-2" />);
    const badge = screen.getByTestId("ai-badge");
    expect(badge.className).toContain("ml-2");
  });
});
