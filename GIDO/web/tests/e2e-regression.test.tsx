import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { AppRouter } from "@/AppRouter";

/**
 * T8-1 — E2E 회귀 테스트 3건
 * fulfills: G-SFR-MIG-003
 *
 * v1 URL → 308 리다이렉트 → 올바른 v2 뷰 렌더링 end-to-end 검증
 * 3개 플로우: 스펙(Spec), 코드(Code), 품질(Quality)
 */

function renderE2E(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <AppRouter />
    </MemoryRouter>,
  );
}

describe("E2E regression — Spec flow", () => {
  it("v1 /specs → v2 /workflow with workflow view", () => {
    renderE2E("/specs");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "workflow");
  });

  it("v1 /specs/abc → v2 /workflow with project view", () => {
    renderE2E("/specs/abc");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "projects");
  });

  it("v1 /amen → v2 /engines/muse engine detail", () => {
    renderE2E("/amen");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "engines");
  });
});

describe("E2E regression — Code flow", () => {
  it("v1 /quality → v2 /quality view", () => {
    renderE2E("/quality");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });

  it("v1 /sync → v2 /quality view", () => {
    renderE2E("/sync");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });

  it("v1 /impact → v2 /quality view", () => {
    renderE2E("/impact");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });
});

describe("E2E regression — Quality flow", () => {
  it("v1 /muse → v2 /engines view", () => {
    renderE2E("/muse");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "engines");
  });

  it("v1 /constitution → v2 /quality view", () => {
    renderE2E("/constitution");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "quality");
  });

  it("v1 /context → v2 /projects view", () => {
    renderE2E("/context");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "projects");
  });
});
