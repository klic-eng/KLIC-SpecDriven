import { describe, it, expect } from "vitest";
import { resolveRedirect, V1_TO_V2 } from "./redirects";

/**
 * Phase 1 / T1-2 — V1 → V2 라우트 리다이렉트 매핑
 * fulfills:
 *   - G-SFR-IA-002 (28개 v1 페이지 흡수 매핑)
 *   - G-SFR-IA-003 (라우트 매핑 표를 정규소스로 강제)
 *   - G-SFR-MIG-002 (308 리다이렉트 — SPA 내부 <Navigate replace>로 한정)
 *   - AC-1 (사이드바 5뷰 + v1 경로 자동 이동)
 *
 * 정규소스: docs/route-migration.md §4
 */

describe("V1_TO_V2 매핑 표 무결성", () => {
  it("docs/route-migration.md §4의 21개 리다이렉트와 1:1 일치 (login 제외)", () => {
    const expectedV1Paths = [
      "/specs",
      "/specs/:id",
      "/specs/:id/:phase",
      "/specs/:id/steering",
      "/constitution",
      "/compliance",
      "/sync",
      "/search",
      "/diff/:id",
      "/impact",
      "/impact/:id",
      "/impact/:id/:phase",
      "/code-review",
      "/security-audit",
      "/quality-gate",
      "/amen",
      "/fde",
      "/muse",
      "/muse/patterns",
      "/muse/instincts",
      "/muse/search",
      "/muse/memory",
      "/copula",
      "/context",
      "/guide",
    ];
    const actual = V1_TO_V2.map((r) => r.from);
    expect(actual.sort()).toEqual(expectedV1Paths.sort());
  });
});

describe("resolveRedirect — 정적 경로", () => {
  it.each([
    ["/constitution", "/quality?tab=compliance"],
    ["/compliance", "/quality?tab=compliance"],
    ["/sync", "/quality?tab=sync-status"],
    ["/impact", "/quality?tab=impact"],
    ["/code-review", "/workflow?stage=code-review"],
    ["/security-audit", "/workflow?stage=security-audit"],
    ["/quality-gate", "/workflow/gate-check"],
    ["/amen", "/engines/muse"],
    ["/fde", "/engines/fde"],
    ["/muse", "/engines/muse"],
    ["/muse/patterns", "/engines/muse?tab=patterns"],
    ["/copula", "/engines/copula"],
    ["/context", "/projects"],
    ["/guide", "/projects?tab=guide"],
  ])("%s → %s", (from, expected) => {
    expect(resolveRedirect(from)).toBe(expected);
  });
});

describe("resolveRedirect — 동적 세그먼트 보존", () => {
  it("/specs/:id → /projects/:id", () => {
    expect(resolveRedirect("/specs/auth-feature")).toBe("/projects/auth-feature");
  });

  it("/specs/:id/steering → /projects/:id/steering", () => {
    expect(resolveRedirect("/specs/abc-123/steering")).toBe(
      "/projects/abc-123/steering"
    );
  });

  it("/specs/:id/:phase → /projects/:id?phase=:phase", () => {
    expect(resolveRedirect("/specs/auth/validate")).toBe(
      "/projects/auth?phase=validate"
    );
  });

  it("/diff/:id → /projects/:id/diff", () => {
    expect(resolveRedirect("/diff/abc")).toBe("/projects/abc/diff");
  });

  it("/impact/:id → /projects/:id/impact", () => {
    expect(resolveRedirect("/impact/abc")).toBe("/projects/abc/impact");
  });

  it("/impact/:id/:phase → /projects/:id/impact?phase=:phase", () => {
    expect(resolveRedirect("/impact/abc/code")).toBe(
      "/projects/abc/impact?phase=code"
    );
  });
});

describe("resolveRedirect — 매핑 없음", () => {
  it("v2 경로는 그대로 둔다 (리다이렉트 안 함)", () => {
    expect(resolveRedirect("/overview")).toBeNull();
    expect(resolveRedirect("/workflow")).toBeNull();
    expect(resolveRedirect("/projects")).toBeNull();
  });

  it("로그인 경로는 리다이렉트 대상 아님", () => {
    expect(resolveRedirect("/login")).toBeNull();
  });

  it("루트 / 는 리다이렉트 대상 아님 (Overview 직결)", () => {
    expect(resolveRedirect("/")).toBeNull();
  });

  it("알 수 없는 경로는 null", () => {
    expect(resolveRedirect("/totally-unknown")).toBeNull();
  });
});

describe("V1_TO_V2 매핑 표 — 중복 금지 (K-INV-001)", () => {
  it("동일 from 경로가 두 번 정의되지 않는다", () => {
    const froms = V1_TO_V2.map((r) => r.from);
    const unique = new Set(froms);
    expect(unique.size).toBe(froms.length);
  });
});
