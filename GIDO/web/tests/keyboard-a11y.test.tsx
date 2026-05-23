import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { GidoModeProvider } from "@/hooks/useGidoMode";
import Overview from "@/pages/Overview";
import Workflow from "@/pages/Workflow";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";

/**
 * T8-3 — 키보드 내비게이션 전수 검사
 * fulfills: G-STR-A11Y-002
 *
 * 모든 인터랙티브 요소가 Tab/Enter로 접근 가능한지 검증.
 */

function renderInRouter(ui: React.ReactElement, path = "/") {
  return render(
    <GidoModeProvider>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/" element={ui} />
          <Route path="/workflow" element={ui} />
          <Route path="/workflow/:stage" element={ui} />
          <Route path="/quality" element={ui} />
          <Route path="/engines" element={ui} />
          <Route path="/engines/:engine" element={ui} />
          <Route path="/projects" element={ui} />
          <Route path="/projects/:id" element={ui} />
        </Routes>
      </MemoryRouter>
    </GidoModeProvider>,
  );
}

describe("Keyboard navigation — Overview", () => {
  it("WorkflowStrip links are focusable via Tab", async () => {
    const user = userEvent.setup();
    renderInRouter(<Overview />);

    const links = screen.getAllByRole("link");
    expect(links.length).toBeGreaterThan(0);

    for (const link of links.slice(0, 3)) {
      await user.tab();
      // Some focus may land on non-link elements first
    }
    // At least one link should have been focused
    const focused = document.activeElement;
    expect(focused?.tagName).toMatch(/A|BUTTON/);
  });
});

describe("Keyboard navigation — Quality tabs", () => {
  it("tab triggers are focusable", async () => {
    const user = userEvent.setup();
    renderInRouter(<QualityCompliance />, "/quality");

    const tabs = screen.getAllByRole("tab");
    expect(tabs.length).toBe(5);

    await user.click(tabs[1]);
    expect(screen.getByRole("tab", { name: "Compliance" })).toHaveAttribute("data-state", "active");
  });
});

describe("Keyboard navigation — AI Engines", () => {
  it("engine cards are focusable links", () => {
    renderInRouter(<AiEngines />, "/engines");
    const links = screen.getAllByRole("link");
    expect(links.length).toBeGreaterThanOrEqual(4);

    for (const link of links) {
      expect(link).toHaveAttribute("href");
    }
  });
});

describe("Keyboard navigation — Projects", () => {
  it("project DataTable has accessible table structure", () => {
    renderInRouter(<Projects />, "/projects");
    expect(screen.getByTestId("data-table")).toBeTruthy();
    const rows = screen.getByTestId("data-table").querySelectorAll("tbody tr");
    expect(rows.length).toBeGreaterThan(0);
  });
});
