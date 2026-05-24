import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Layout } from "./Layout";
import { ThemeProvider } from "@/hooks/useTheme";
import { I18nProvider } from "@/i18n/I18nProvider";

function renderLayout() {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter>
        <ThemeProvider>
          <I18nProvider>
            <Layout>
              <div data-testid="layout-child">content</div>
            </Layout>
          </I18nProvider>
        </ThemeProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("Layout global header", () => {
  it("places new project creation on the GIDO Platform header control", () => {
    renderLayout();

    expect(screen.getByRole("link", { name: /gido platform/i })).toHaveAttribute("href", "/projects");
    expect(screen.getByTestId("global-create-project-btn")).toHaveAttribute("href", "/projects?create=1");
  });

  it("keeps the global header height aligned with the sidebar header", () => {
    const { container } = renderLayout();

    expect(container.querySelector("header.hidden")).toHaveClass("h-16");
    expect(container.querySelector("aside > div:first-child")).toHaveClass("h-16");
  });
});
