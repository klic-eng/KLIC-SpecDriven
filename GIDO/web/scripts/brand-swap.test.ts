import { describe, it, expect } from "vitest";
import { resolveBrandTokens, BRAND_PROFILES, type BrandProfile } from "./brand-swap";

/**
 * T10-1 — 브랜드 교체 PoC (Reference 단일파일)
 * fulfills: G-DAR-TOKEN-005
 *
 * Reference 레이어(2-reference.css) 단일 파일 교체로
 * 전체 브랜드 색상 전환이 가능함을 검증.
 */

describe("Brand swap PoC", () => {
  it("default profile has expected token keys", () => {
    const tokens = resolveBrandTokens(BRAND_PROFILES.default);
    expect(tokens).toHaveProperty("--brand-primary");
    expect(tokens).toHaveProperty("--brand-accent");
    expect(tokens).toHaveProperty("--brand-danger");
    expect(tokens).toHaveProperty("--brand-warning");
  });

  it("custom profile overrides primary color", () => {
    const custom: BrandProfile = {
      name: "test-brand",
      primary: "#ff0000",
      primaryStrong: "#cc0000",
      accent: "#00ff00",
      accentStrong: "#00cc00",
      danger: "#ff6600",
      dangerStrong: "#cc5500",
      warning: "#ffff00",
      warningStrong: "#cccc00",
      neutral50: "#f8f8f8",
      neutral200: "#ddd",
      neutral400: "#999",
      neutral500: "#777",
      neutral600: "#555",
      neutral700: "#333",
      neutral800: "#222",
      neutral900: "#111",
      neutral950: "#000",
    };

    const tokens = resolveBrandTokens(custom);
    expect(tokens["--brand-primary"]).toBe("#ff0000");
    expect(tokens["--brand-accent"]).toBe("#00ff00");
  });

  it("generated CSS contains all required variables", () => {
    const tokens = resolveBrandTokens(BRAND_PROFILES.default);
    const cssVars = Object.keys(tokens);
    expect(cssVars.length).toBeGreaterThanOrEqual(16);
  });

  it("different profiles produce different primary values", () => {
    const t1 = resolveBrandTokens(BRAND_PROFILES.default);
    const t2 = resolveBrandTokens({
      ...BRAND_PROFILES.default,
      primary: "#ff0000",
    });
    expect(t1["--brand-primary"]).not.toBe(t2["--brand-primary"]);
  });
});
