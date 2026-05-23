/// <reference types="node" />
import { describe, it, expect } from "vitest";
import {
  classifyTokenLayer,
  evaluateGovernance,
  type GovernanceVerdict,
} from "./token-governance";

/**
 * Phase 0 / T0-7 — Token Governance CI Logic
 * fulfills: G-DAR-TOKEN-007, AC-5 (Primitive 변경 PR 라벨 차단)
 *
 * 거버넌스 규칙:
 *   - Primitive (1-primitive.css)            → label: design-system-owner
 *   - Reference (2-reference.css)            → label: brand-owner
 *   - System    (3-system*.css)              → label: design-system-owner
 *   - Component (4-component.css)            → no label required
 *   - Variant   (5-variant.css)              → no label required
 */

describe("classifyTokenLayer", () => {
  it.each([
    ["GIDO/web/src/styles/tokens/1-primitive.css", "primitive"],
    ["GIDO/web/src/styles/tokens/2-reference.css", "reference"],
    ["GIDO/web/src/styles/tokens/3-system.css", "system"],
    ["GIDO/web/src/styles/tokens/3-system-light.css", "system"],
    ["GIDO/web/src/styles/tokens/4-component.css", "component"],
    ["GIDO/web/src/styles/tokens/5-variant.css", "variant"],
    ["GIDO/web/src/index.css", null],
    ["GIDO/web/src/components/ui/button.tsx", null],
    ["docs/route-migration.md", null],
  ])("path %s → layer %s", (path, expected) => {
    expect(classifyTokenLayer(path)).toBe(expected);
  });
});

describe("evaluateGovernance", () => {
  it("approves when no token files are touched", () => {
    const result = evaluateGovernance({
      changedFiles: ["src/components/ui/button.tsx", "README.md"],
      labels: [],
    });
    expect(result.verdict).toBe<GovernanceVerdict>("approved");
    expect(result.reason).toMatch(/no token/i);
  });

  it("approves Component-only changes regardless of labels", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/4-component.css"],
      labels: [],
    });
    expect(result.verdict).toBe("approved");
  });

  it("approves Variant-only changes regardless of labels", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/5-variant.css"],
      labels: [],
    });
    expect(result.verdict).toBe("approved");
  });

  it("blocks Primitive changes without design-system-owner label (AC-5)", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/1-primitive.css"],
      labels: ["enhancement"],
    });
    expect(result.verdict).toBe("blocked");
    expect(result.requiredLabels).toContain("design-system-owner");
  });

  it("approves Primitive changes with design-system-owner label", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/1-primitive.css"],
      labels: ["design-system-owner"],
    });
    expect(result.verdict).toBe("approved");
  });

  it("blocks Reference changes without brand-owner label", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/2-reference.css"],
      labels: [],
    });
    expect(result.verdict).toBe("blocked");
    expect(result.requiredLabels).toContain("brand-owner");
  });

  it("approves Reference changes with brand-owner label", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/2-reference.css"],
      labels: ["brand-owner"],
    });
    expect(result.verdict).toBe("approved");
  });

  it("blocks System changes without design-system-owner label", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/3-system.css"],
      labels: [],
    });
    expect(result.verdict).toBe("blocked");
    expect(result.requiredLabels).toContain("design-system-owner");
  });

  it("aggregates required labels when multiple gated layers change", () => {
    const result = evaluateGovernance({
      changedFiles: [
        "GIDO/web/src/styles/tokens/1-primitive.css",
        "GIDO/web/src/styles/tokens/2-reference.css",
      ],
      labels: [],
    });
    expect(result.verdict).toBe("blocked");
    expect(result.requiredLabels).toEqual(
      expect.arrayContaining(["design-system-owner", "brand-owner"])
    );
  });

  it("approves when all required labels are present for multi-layer change", () => {
    const result = evaluateGovernance({
      changedFiles: [
        "GIDO/web/src/styles/tokens/1-primitive.css",
        "GIDO/web/src/styles/tokens/2-reference.css",
      ],
      labels: ["design-system-owner", "brand-owner"],
    });
    expect(result.verdict).toBe("approved");
  });

  it("ignores duplicate labels and irrelevant labels", () => {
    const result = evaluateGovernance({
      changedFiles: ["GIDO/web/src/styles/tokens/1-primitive.css"],
      labels: ["bug", "design-system-owner", "design-system-owner", "ui"],
    });
    expect(result.verdict).toBe("approved");
  });
});
