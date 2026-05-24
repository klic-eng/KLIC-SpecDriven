import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { Sidebar } from "./Sidebar";

/**
 * T1-5 Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 사이드바), G-SFR-MIG-001 (v1 링크 제거)
 */

function renderAt(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="*" element={<Sidebar />} />
      </Routes>
    </MemoryRouter>,
  );
}

function exactLabel(label: string) {
  return new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`, "i");
}

const V2_NAV = [
  { path: "/", label: "Overview" },
  { path: "/workflow", label: "Workflow" },
  { path: "/analyze", label: "Analysis" },
  { path: "/quality", label: "Quality & Compliance" },
  { path: "/engines", label: "AI Engines" },
  { path: "/projects", label: "Projects" },
] as const;

const SUB_NAV = [
  { path: "/specs", label: "Specs" },
  { path: "/workflow", label: "Pipeline" },
  { path: "/workflow/code-review", label: "Code Review" },
  { path: "/web-analysis", label: "Web Analysis" },
  { path: "/workflow/analyze-gap", label: "Gap Analysis" },
  { path: "/copula", label: "Copula Graph" },
  { path: "/engines/sponte", label: "Sponte" },
  { path: "/engines/muse", label: "MUSE" },
  { path: "/engines/copula", label: "Copula" },
  { path: "/engines/fde", label: "FDE" },
] as const;

// v1 경로 — 사이드바에 직접 노출되면 안 됨
const V1_GONE = [
  "/constitution",
  "/sync",
  "/search",
  "/diff",
  "/impact",
  "/muse",
  "/context",
  "/fde",
  "/guide",
];

describe("Sidebar (v2 — 5뷰)", () => {
  it("renders top-level navigation items", () => {
    renderAt("/");
    for (const { label } of V2_NAV) {
      expect(screen.getByRole("link", { name: exactLabel(label) })).toBeTruthy();
    }
  });

  it.each(V2_NAV.map((n) => [n.label, n.path] as const))(
    "contains nav item '%s' → %s",
    (_label, path) => {
      renderAt("/");
      // end prop on "/" means exact match, others are prefix
      const expected = path === "/" ? "/" : path;
      const link = screen.getByRole("link", { name: exactLabel(_label) });
      expect(link).toHaveAttribute("href", expected);
    },
  );

  it.each(SUB_NAV.map((n) => [n.label, n.path] as const))(
    "contains sub-nav item '%s' → %s",
    (_label, path) => {
      renderAt("/");
      const link = screen.getByRole("link", { name: exactLabel(_label) });
      expect(link).toHaveAttribute("href", path);
    },
  );

  it("marks the active route with aria-current", () => {
    renderAt("/workflow");
    const active = screen.getByRole("link", { name: /pipeline/i });
    expect(active).toHaveAttribute("aria-current", "page");
    const links = screen.getAllByRole("link");
    const withCurrent = links.filter(
      (l) => l.getAttribute("aria-current") === "page",
    );
    expect(withCurrent.map((link) => link.textContent)).toEqual(["Workflow", "Pipeline"]);
  });

  it("marks nested AI engine routes active", () => {
    renderAt("/engines/muse");
    expect(screen.getByRole("link", { name: /muse/i })).toHaveAttribute("aria-current", "page");
  });

  it("does not render any v1 page links", () => {
    renderAt("/");
    const hrefs = screen.getAllByRole("link").map((link) => link.getAttribute("href"));
    V1_GONE.forEach((v1) => {
      expect(hrefs).not.toContain(v1);
    });
  });

  it("uses sidebar design tokens from component layer", () => {
    renderAt("/");
    const aside = screen.getByRole("navigation").closest("aside");
    expect(aside).toBeTruthy();
    const style = getComputedStyle(aside!);
    // 최소 1개 이상 sidebar 토큰이 적용됐는지 확인
    expect(style.getPropertyValue("background-color")).toBeTruthy();
  });

  it("calls onNavigate callback on link click", async () => {
    let called = false;
    render(
      <MemoryRouter initialEntries={["/"]}>
        <Routes>
          <Route path="*" element={<Sidebar onNavigate={() => { called = true; }} />} />
        </Routes>
      </MemoryRouter>,
    );
    const link = screen.getByRole("link", { name: /^workflow$/i });
    link.click();
    expect(called).toBe(true);
  });
});
