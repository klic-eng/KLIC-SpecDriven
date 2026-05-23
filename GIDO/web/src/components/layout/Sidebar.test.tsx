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

const V2_NAV = [
  { path: "/", label: "Overview" },
  { path: "/workflow", label: "Workflow" },
  { path: "/quality", label: "Quality & Compliance" },
  { path: "/engines", label: "AI Engines" },
  { path: "/projects", label: "Projects" },
] as const;

// v1 경로 — 사이드바에 직접 노출되면 안 됨
const V1_GONE = [
  "/specs",
  "/constitution",
  "/sync",
  "/search",
  "/diff",
  "/impact",
  "/muse",
  "/copula",
  "/context",
  "/fde",
  "/guide",
];

describe("Sidebar (v2 — 5뷰)", () => {
  it("renders exactly 5 NavLink items", () => {
    renderAt("/");
    const links = screen.getAllByRole("link");
    expect(links).toHaveLength(V2_NAV.length);
  });

  it.each(V2_NAV.map((n) => [n.label, n.path] as const))(
    "contains nav item '%s' → %s",
    (_label, path) => {
      renderAt("/");
      // end prop on "/" means exact match, others are prefix
      const expected = path === "/" ? "/" : path;
      const link = screen.getByRole("link", { name: new RegExp(_label, "i") });
      expect(link).toHaveAttribute("href", expected);
    },
  );

  it("marks the active route with aria-current", () => {
    renderAt("/workflow");
    const active = screen.getByRole("link", { name: /workflow/i });
    expect(active).toHaveAttribute("aria-current", "page");
    // 다른 링크는 aria-current 없음
    const links = screen.getAllByRole("link");
    const withCurrent = links.filter(
      (l) => l.getAttribute("aria-current") === "page",
    );
    expect(withCurrent).toHaveLength(1);
  });

  it("does not render any v1 page links", () => {
    renderAt("/");
    V1_GONE.forEach((v1) => {
      expect(
        screen.queryByRole("link", { name: new RegExp(v1.replace("/", ""), "i") }),
      ).toBeNull();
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
    const link = screen.getByRole("link", { name: /workflow/i });
    link.click();
    expect(called).toBe(true);
  });
});
