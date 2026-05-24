import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { AppRouter } from "@/AppRouter";

const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });

function renderE2E(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <AppRouter />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("E2E regression — Spec flow", () => {
  it("/specs renders Spec management view", () => {
    renderE2E("/specs");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "specs");
  });

  it("/specs/abc renders Spec management detail view", () => {
    renderE2E("/specs/abc");
    const root = screen.getByTestId("view-root");
    expect(root).toHaveAttribute("data-view", "specs");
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
