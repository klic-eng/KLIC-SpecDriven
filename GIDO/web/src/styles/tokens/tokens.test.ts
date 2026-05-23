/// <reference types="node" />
import { describe, it, expect } from "vitest";
import { readFileSync, existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Phase 0 / T0-3~T0-6 — 5계층 디자인 토큰 구조 검증
 * fulfills:
 *   - G-DAR-TOKEN-001 (5계층 구조)
 *   - G-DAR-TOKEN-002 (CSS Variables 구현)
 *   - G-DAR-TOKEN-003 (다크 모드 기본)
 *   - K-INV-001 (정규소스 단일성: 토큰은 이 디렉토리에만)
 */

const __dirname = dirname(fileURLToPath(import.meta.url));
const T = (name: string) => resolve(__dirname, name);

const LAYERS = [
  "1-primitive.css",
  "2-reference.css",
  "3-system.css",
  "3-system-light.css",
  "4-component.css",
  "5-variant.css",
] as const;

const read = (name: string) => readFileSync(T(name), "utf8");

describe("5-tier design tokens — file existence", () => {
  it.each(LAYERS)("file %s exists", (file) => {
    expect(existsSync(T(file))).toBe(true);
  });
});

describe("5-tier design tokens — CSS variables only (G-DAR-TOKEN-002)", () => {
  it.each(LAYERS)("%s defines CSS custom properties (--*)", (file) => {
    const content = read(file);
    expect(content).toMatch(/--[a-z][a-z0-9-]*\s*:/);
  });

  it.each(LAYERS)("%s must not import tailwindcss (token layer purity)", (file) => {
    const content = read(file);
    expect(content).not.toMatch(/@import\s+["']tailwindcss/);
    expect(content).not.toMatch(/@apply\s+/);
  });
});

describe("Layer 1 — Primitive (G-DAR-TOKEN-001)", () => {
  const content = read("1-primitive.css");

  it("contains slate palette (required colors)", () => {
    expect(content).toMatch(/--color-slate-50\s*:/);
    expect(content).toMatch(/--color-slate-900\s*:/);
  });

  it("contains brand-relevant primitives (blue, red, emerald, amber)", () => {
    expect(content).toMatch(/--color-blue-500\s*:/);
    expect(content).toMatch(/--color-red-500\s*:/);
    expect(content).toMatch(/--color-emerald-500\s*:/);
    expect(content).toMatch(/--color-amber-500\s*:/);
  });

  it("must not reference other token layers (Primitive is leaf)", () => {
    expect(content).not.toMatch(/var\(--brand-/);
    expect(content).not.toMatch(/var\(--bg-/);
    expect(content).not.toMatch(/var\(--button-/);
  });
});

describe("Layer 2 — Reference (multi-brand entry point)", () => {
  const content = read("2-reference.css");

  it("defines brand tokens (brand.primary, brand.accent)", () => {
    expect(content).toMatch(/--brand-primary\s*:/);
    expect(content).toMatch(/--brand-accent\s*:/);
  });

  it("references only Primitive layer (var(--color-*))", () => {
    const vars = content.match(/var\(--[a-z0-9-]+\)/g) ?? [];
    expect(vars.length).toBeGreaterThan(0);
    vars.forEach((v: string) => {
      expect(v).toMatch(/var\(--color-/);
    });
  });
});

describe("Layer 3 — System (semantic, dark default — G-DAR-TOKEN-003)", () => {
  const dark = read("3-system.css");
  const light = read("3-system-light.css");

  it("dark variant uses :root selector (default theme)", () => {
    expect(dark).toMatch(/:root\s*\{/);
  });

  it("light variant uses [data-theme=light] selector (opt-in)", () => {
    expect(light).toMatch(/\[data-theme=["']?light["']?\]/);
  });

  it("dark defines required semantic tokens", () => {
    expect(dark).toMatch(/--bg-surface\s*:/);
    expect(dark).toMatch(/--bg-elevated\s*:/);
    expect(dark).toMatch(/--text-primary\s*:/);
    expect(dark).toMatch(/--text-muted\s*:/);
    expect(dark).toMatch(/--border-default\s*:/);
    expect(dark).toMatch(/--status-success\s*:/);
    expect(dark).toMatch(/--status-warning\s*:/);
    expect(dark).toMatch(/--status-danger\s*:/);
  });

  it("light overrides the same semantic tokens as dark", () => {
    const semanticTokens = [
      "--bg-surface",
      "--bg-elevated",
      "--text-primary",
      "--text-muted",
      "--border-default",
    ];
    semanticTokens.forEach((t) => {
      expect(light).toMatch(new RegExp(`${t}\\s*:`));
    });
  });
});

describe("Layer 4 — Component", () => {
  const content = read("4-component.css");

  it("defines representative component tokens", () => {
    expect(content).toMatch(/--button-primary-bg\s*:/);
    expect(content).toMatch(/--card-bg\s*:/);
  });

  it("references only System / Reference layers for color tokens (no Primitive color leak)", () => {
    const vars = content.match(/var\(--[a-z0-9-]+\)/g) ?? [];
    expect(vars.length).toBeGreaterThan(0);
    vars.forEach((v: string) => {
      const isColorPrimitive = /var\(--color-/.test(v);
      expect(isColorPrimitive).toBe(false);
    });
  });

  it("color references go through System or Reference (brand-/bg-/text-/border-/status-/ring-)", () => {
    const vars = content.match(/var\(--[a-z0-9-]+\)/g) ?? [];
    const colorIntents = vars.filter((v: string) =>
      /var\(--(brand-|bg-|text-|border-|status-|ring-|tooltip-|card-|button-|stage-|sidebar-|header-|input-|dialog-|kpi-)/.test(v)
    );
    expect(colorIntents.length).toBeGreaterThan(0);
  });
});

describe("Layer 5 — Variant", () => {
  const content = read("5-variant.css");

  it("defines variant tokens (state-based)", () => {
    expect(content).toMatch(/--button-primary-bg-hover\s*:/);
  });
});
