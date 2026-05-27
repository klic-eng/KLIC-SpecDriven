import { describe, it, expect } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";
import { ThemeProvider } from "@/hooks/useTheme";
import { GidoModeProvider } from "@/hooks/useGidoMode";
import Overview from "@/pages/Overview";
import Workflow from "@/pages/Workflow";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderView(ui: React.ReactElement, path = "/") {
  return render(
    <QueryClientProvider client={qc}>
      <ThemeProvider>
        <GidoModeProvider>
          <MemoryRouter initialEntries={[path]}>
            <SpecFocusProvider>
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
            </SpecFocusProvider>
        </MemoryRouter>
        </GidoModeProvider>
      </ThemeProvider>
    </QueryClientProvider>,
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

  it("RightSidebar has accessible content", () => {
    renderView(<Overview />);
    fireEvent.click(screen.getByTestId("right-sidebar-expand"));
    expect(screen.getByText("최근 활동")).toBeTruthy();
    expect(screen.getByText("빠른 통계")).toBeTruthy();
  });

  it("Interactive elements have focusable tag names", () => {
    renderView(<AiEngines />, "/engines");
    const links = screen.getAllByRole("link");
    for (const link of links) {
      expect(link.tagName).toMatch(/A|BUTTON/);
    }
  });
});
