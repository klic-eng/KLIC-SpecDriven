import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";
import Overview from "@/pages/Overview";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

describe("Overview LCP structural guarantees", () => {
  it("renders all major sections in first paint", () => {
    render(
      <QueryClientProvider client={qc}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="/" element={<Overview />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    expect(screen.getByTestId("kpi-grid")).toBeTruthy();
    expect(screen.getByText("성능 추이")).toBeTruthy();
    expect(screen.getByTestId("data-table")).toBeTruthy();
    expect(screen.getByTestId("right-sidebar")).toBeTruthy();
  });

  it("has no lazy-loaded images or external resources", () => {
    const { container } = render(
      <QueryClientProvider client={qc}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="/" element={<Overview />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    const images = container.querySelectorAll("img");
    expect(images.length).toBe(0);
  });

  it("renders 8 KPI cards synchronously (API-backed)", () => {
    render(
      <QueryClientProvider client={qc}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="/" element={<Overview />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    const cards = screen.getAllByTestId("kpi-card");
    expect(cards.length).toBe(8);
  });
});
