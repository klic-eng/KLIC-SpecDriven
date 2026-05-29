import { describe, it, expect } from "vitest";
import { lintColorCompliance } from "./no-hardcoded-colors";

/**
 * T4-2 — Tailwind 임의 색·hex 사용 금지
 * fulfills: G-COR-CONST-002 (K-INV-001 정규소스)
 */

describe("no-hardcoded-colors", () => {
  it("flags hex colors in className", () => {
    const violations = lintColorCompliance('className="text-[#ff0000] bg-[#00ff00]"');
    expect(violations.length).toBeGreaterThanOrEqual(2);
  });

  it("flags arbitrary Tailwind color values", () => {
    const violations = lintColorCompliance('className="bg-[rgb(255,0,0)]"');
    expect(violations.length).toBeGreaterThanOrEqual(1);
  });

  it("passes CSS variable references", () => {
    const violations = lintColorCompliance('className="text-[var(--text-primary)]"');
    expect(violations).toHaveLength(0);
  });

  it("passes standard Tailwind color classes", () => {
    const violations = lintColorCompliance('className="bg-blue-500 text-gray-900"');
    expect(violations).toHaveLength(0);
  });

  it("passes arbitrary non-color values (sizes, opacity)", () => {
    const violations = lintColorCompliance('className="w-[100px] opacity-[0.5]"');
    expect(violations).toHaveLength(0);
  });

  it("flags inline style hex colors", () => {
    const violations = lintColorCompliance('style={{ color: "#ff0000" }}');
    expect(violations.length).toBeGreaterThanOrEqual(1);
  });

  it("passes inline style CSS variable references", () => {
    const violations = lintColorCompliance('style={{ color: "var(--text-primary)" }}');
    expect(violations).toHaveLength(0);
  });
});
