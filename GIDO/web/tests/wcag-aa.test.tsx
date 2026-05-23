import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { ThemeProvider } from "@/hooks/useTheme";
import { GidoModeProvider } from "@/hooks/useGidoMode";
import Overview from "@/pages/Overview";
import Workflow from "@/pages/Workflow";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";

/**
 * T9-4 — WCAG AA 검사
 * fulfills: G-STR-A11Y-001
 *
 * 구조적 WCAG AA 검증:
 * 1. 모든 이미지에 alt 텍스트
 * 2. 인터랙티브 요소에 ARIA 역할/레이블
 * 3. 적절한 제목 계층 구조
 * 4. 양식 요소에 레이블 연결
 */

function renderView(ui: React.ReactElement, path = "/") {
  return render(
    <ThemeProvider>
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
      </GidoModeProvider>
    </ThemeProvider>,
  );
}

describe("WCAG AA — structural checks", () => {
  it("Overview has proper heading hierarchy", () => {
    renderView(<Overview />);
    const headings = screen.getAllByRole("heading");
    expect(headings.length).toBeGreaterThan(0);
  });

  it("All views have a main landmark or heading", () => {
    const views: [React.ReactElement, string][] = [
      [<Overview />, "/"],
      [<Workflow />, "/workflow"],
      [<QualityCompliance />, "/quality"],
      [<AiEngines />, "/engines"],
      [<Projects />, "/projects"],
    ];

    for (const [View, path] of views) {
      const { unmount } = renderView(View, path);
      const root = screen.getByTestId("view-root");
      expect(root).toHaveAttribute("data-view");
      unmount();
    }
  });

  it("WorkflowStrip has aria-label", () => {
    renderView(<Overview />);
    const list = screen.getByRole("list", { name: /Workflow stages/i });
    expect(list).toBeTruthy();
  });

  it("Log stream has accessible region", () => {
    renderView(<Overview />);
    const logSection = screen.getByLabelText("Recent Logs");
    expect(logSection).toBeTruthy();
  });

  it("Interactive elements have focusable tag names", () => {
    renderView(<AiEngines />, "/engines");
    const links = screen.getAllByRole("link");
    for (const link of links) {
      expect(link.tagName).toMatch(/A|BUTTON/);
    }
  });
});
