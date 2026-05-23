import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import AiEngines from "./AiEngines";

/**
 * T6-3 — AI Engines 뷰 (4개 엔진 통합)
 * fulfills: G-SFR-IA-002 (Muse/Copula/FDE 흡수), G-UIR-OV-002 (엔진 상태)
 */

function renderWithRouter(path: string) {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/engines" element={<AiEngines />} />
        <Route path="/engines/:engine" element={<AiEngines />} />
      </Routes>
    </MemoryRouter>,
  );
}

const ENGINES = ["Sponte", "MUSE", "Copula", "FDE"] as const;

describe("AiEngines view", () => {
  it("renders 4 engine cards on main view", () => {
    renderWithRouter("/engines");
    const cards = screen.getAllByTestId(/engine-card-/);
    expect(cards.length).toBe(4);
  });

  it("each engine card shows engine name", () => {
    renderWithRouter("/engines");
    for (const name of ENGINES) {
      expect(screen.getByText(name)).toBeTruthy();
    }
  });

  it("each engine card shows a status badge", () => {
    renderWithRouter("/engines");
    const badges = screen.getAllByTestId(/engine-status-/);
    expect(badges.length).toBe(4);
  });

  it("renders engine detail panel when engine param is present", () => {
    renderWithRouter("/engines/sponte");
    const panel = screen.getByTestId("engine-detail-panel");
    expect(panel).toHaveAttribute("data-engine", "sponte");
  });

  it("shows overview when no engine param", () => {
    renderWithRouter("/engines");
    const overview = screen.getByTestId("engines-overview");
    expect(overview).toBeTruthy();
  });
});
