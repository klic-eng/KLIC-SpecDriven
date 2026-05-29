import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";
import { GidoModeProvider } from "@/hooks/useGidoMode";
import Overview from "@/pages/Overview";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderInRouter(ui: React.ReactElement, path = "/") {
  return render(
    <QueryClientProvider client={qc}>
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
    </QueryClientProvider>,
  );
}

describe("Keyboard navigation — Overview", () => {
  it("WorkflowStrip links are focusable via Tab", async () => {
    const user = userEvent.setup();
    renderInRouter(<Overview />);

    const links = screen.getAllByRole("link");
    expect(links.length).toBeGreaterThan(0);

    for (let i = 0; i < Math.min(3, links.length); i += 1) {
      await user.tab();
    }
    const focused = document.activeElement;
    expect(focused?.tagName).toMatch(/A|BUTTON/);
  });
});

describe("Keyboard navigation — Quality tabs", () => {
  it("tab triggers are focusable", async () => {
    const user = userEvent.setup();
    renderInRouter(<QualityCompliance />, "/quality");

    const tabs = screen.getAllByRole("tab");
    expect(tabs.length).toBe(6);

    await user.click(screen.getByRole("tab", { name: "컴플라이언스" }));
    expect(screen.getByRole("tab", { name: "컴플라이언스" })).toHaveAttribute("data-state", "active");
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
  it("project DataTable renders table element", () => {
    renderInRouter(<Projects />, "/projects");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });
});
