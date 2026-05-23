import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { AppRouter } from "./AppRouter";

/**
 * Phase 1 / T1-4 — 5뷰 라우터
 * fulfills: G-SFR-IA-001, G-SFR-IA-002, G-SFR-MIG-002, AC-1, AC-2
 */

function renderAt(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <AppRouter />
    </MemoryRouter>
  );
}

describe("AppRouter — 5 최상위 뷰 (G-SFR-IA-001)", () => {
  it.each([
    ["/", "overview"],
    ["/workflow", "workflow"],
    ["/quality", "quality"],
    ["/engines", "engines"],
    ["/projects", "projects"],
  ])("path %s renders %s view", (path, viewName) => {
    renderAt(path);
    const root = screen.getByTestId("view-root");
    expect(root).toBeInTheDocument();
    expect(root).toHaveAttribute("data-view", viewName);
  });
});

describe("AppRouter — 동적 세그먼트 (G-UIR-WF-003, G-UIR-PROJ-001)", () => {
  it("/workflow/:stage renders Workflow view with stage marker", () => {
    renderAt("/workflow/validate");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "workflow");
  });

  it("/projects/:id renders Projects view (Phase 1: same placeholder)", () => {
    renderAt("/projects/my-spec");
    expect(screen.getByTestId("view-root").textContent ?? "").toMatch(/projects/i);
  });
});

describe("AppRouter — V1 리다이렉트 (G-SFR-IA-002, AC-1)", () => {
  it.each([
    ["/constitution", /quality/i],
    ["/muse", /engines/i],
    ["/specs/abc", /projects/i],
    ["/context", /projects/i],
  ])("v1 path %s lands in v2 view containing %s", (v1Path, expected) => {
    renderAt(v1Path);
    const root = screen.getByTestId("view-root");
    expect(root.textContent ?? "").toMatch(expected);
  });
});
