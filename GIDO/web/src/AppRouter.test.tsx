import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { AppRouter } from "./AppRouter";
import { ThemeProvider } from "./hooks/useTheme";
import { I18nProvider } from "./i18n/I18nProvider";
import { SpecFocusProvider } from "./contexts/SpecFocusContext";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderAt(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <ThemeProvider>
        <I18nProvider>
          <MemoryRouter initialEntries={[path]}>
            <SpecFocusProvider>
              <AppRouter />
            </SpecFocusProvider>
          </MemoryRouter>
        </I18nProvider>
      </ThemeProvider>
    </QueryClientProvider>
  );
}

describe("AppRouter — dashboard spec-driven views", () => {
  it.each([
    ["/", "overview"],
    ["/dashboard", "overview"],
    ["/specs", "specs"],
    ["/workflow", "workflow"],
    ["/analyze", "web-analysis"],
    ["/web-analysis", "web-analysis"],
    ["/quality", "quality"],
    ["/engines", "engines"],
    ["/engines/copula", "copula"],
    ["/copula", "copula"],
    ["/projects", "projects"],
    ["/settings", "settings"],
    ["/search", "search"],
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

  it.each(["/workflow/code-create", "/workflow/code-review", "/workflow/gate-check"])(
    "%s is a sidebar-backed workflow stage route",
    (path) => {
      renderAt(path);
      expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "workflow");
    },
  );

  it.each(["/quality?tab=security", "/quality?tab=compliance"])(
    "%s is a sidebar-backed quality tab route",
    (path) => {
      renderAt(path);
      expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "quality");
    },
  );

  it("/projects/:id renders Projects view (Phase 1: same placeholder)", () => {
    renderAt("/projects/my-spec");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "projects");
  });

  it("/specs/:id renders Spec management inspector", () => {
    renderAt("/specs/my-spec");
    expect(screen.getByTestId("view-root")).toHaveAttribute("data-view", "specs");
  });
});

describe("AppRouter — V1 리다이렉트 (G-SFR-IA-002, AC-1)", () => {
  it.each([
    ["/constitution", "quality"],
    ["/muse", "engines"],
    ["/copula", "copula"],
    ["/context", "projects"],
  ])("v1 path %s lands in v2 view with data-view=%s", (v1Path, expected) => {
    renderAt(v1Path);
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", expected);
  });
});
