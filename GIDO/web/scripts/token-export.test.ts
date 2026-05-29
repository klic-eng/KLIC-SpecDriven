import { describe, it, expect } from "vitest";
import { parseTokenLayers, exportTokensJSON } from "./token-export";

/**
 * T10-2 — 토큰 JSON export 빌드 스크립트
 * fulfills: G-DAR-TOKEN-006
 */

const SAMPLE_CSS = `
:root {
  --brand-primary: #3b82f6;
  --brand-accent: #10b981;
  --bg-base: var(--brand-neutral-950);
  --text-primary: var(--brand-neutral-50);
}
`;

describe("Token JSON export", () => {
  it("parses CSS custom properties from :root", () => {
    const tokens = parseTokenLayers(SAMPLE_CSS);
    expect(tokens).toHaveProperty("--brand-primary", "#3b82f6");
    expect(tokens).toHaveProperty("--brand-accent", "#10b981");
  });

  it("preserves var() references", () => {
    const tokens = parseTokenLayers(SAMPLE_CSS);
    expect(tokens["--bg-base"]).toBe("var(--brand-neutral-950)");
  });

  it("exports valid JSON structure", () => {
    const tokens = parseTokenLayers(SAMPLE_CSS);
    const json = exportTokensJSON(tokens);
    const parsed = JSON.parse(json);
    expect(parsed).toHaveProperty("--brand-primary");
    expect(parsed).toHaveProperty("--text-primary");
  });

  it("output is deterministically sorted", () => {
    const tokens = parseTokenLayers(SAMPLE_CSS);
    const json = exportTokensJSON(tokens);
    const keys = Object.keys(JSON.parse(json));
    const sorted = [...keys].sort();
    expect(keys).toEqual(sorted);
  });
});
