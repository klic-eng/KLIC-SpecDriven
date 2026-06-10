import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter, useLocation } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Layout } from "./Layout";
import { ThemeProvider } from "@/hooks/useTheme";
import { I18nProvider } from "@/i18n/I18nProvider";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";

vi.mock("@/hooks/useSpecs", () => ({
  useSpecs: () => ({
    data: {
      specs: [
        { id: "auth", title: "Auth Spec" },
        { id: "pay", title: "Pay Spec" },
      ],
    },
  }),
  useSpec: (id: string) => ({
    data: id
      ? {
          id,
          title: id === "pay" ? "Pay Spec" : "Auth Spec",
        }
      : undefined,
  }),
}));

function renderLayout(path = "/") {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <ThemeProvider>
          <I18nProvider>
            <SpecFocusProvider>
              <Layout>
                <div data-testid="layout-child">content</div>
              </Layout>
            </SpecFocusProvider>
          </I18nProvider>
        </ThemeProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

function LocationProbe() {
  const location = useLocation();
  return <div data-testid="location">{location.pathname + location.search}</div>;
}

describe("Layout global header", () => {
  it("places new project creation on the GIDO Platform header control", () => {
    renderLayout();

    expect(screen.getByRole("link", { name: /gido platform/i })).toHaveAttribute("href", "/projects");
    expect(screen.getByTestId("global-create-project-btn")).toHaveAttribute("href", "/projects?create=1");
  });

  it("shows the selected spec in the global header from a spec route", () => {
    renderLayout("/specs/auth");

    expect(screen.getByRole("link", { name: "선택된 스펙 Auth Spec" })).toHaveAttribute("href", "/specs/auth");
    expect(screen.queryByRole("link", { name: /gido platform/i })).toBeNull();
  });

  it("shows the selected spec in the global header from a spec query", () => {
    renderLayout("/workflow?spec=pay");

    expect(screen.getByRole("link", { name: "선택된 스펙 Pay Spec" })).toHaveAttribute("href", "/specs/pay");
  });

  it("keeps the global header height aligned with the sidebar header", () => {
    const { container } = renderLayout();

    expect(container.querySelector("header.hidden")).toHaveClass("h-16");
    expect(container.querySelector("aside > div:first-child")).toHaveClass("h-16");
  });

  it("submits the global header search to the search route", () => {
    render(
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <MemoryRouter initialEntries={["/"]}>
          <ThemeProvider>
            <I18nProvider>
              <SpecFocusProvider>
                <Layout>
                  <LocationProbe />
                </Layout>
              </SpecFocusProvider>
            </I18nProvider>
          </ThemeProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    const searchInput = screen.getByRole("searchbox", { name: /global search/i });
    fireEvent.change(searchInput, { target: { value: "auth spec" } });
    fireEvent.submit(searchInput.closest("form")!);

    expect(screen.getByTestId("location")).toHaveTextContent("/search?q=auth%20spec");
  });
});
