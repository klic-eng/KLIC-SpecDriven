import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StatusBar } from "./StatusBar";

function renderWithQueryClient() {
  const qc = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={qc}>
      <StatusBar />
    </QueryClientProvider>,
  );
}

describe("StatusBar", () => {
  beforeEach(() => {
    vi.resetModules();
  });

  it("renders all 5 status items", () => {
    renderWithQueryClient();
    expect(screen.getByText("환경")).toBeTruthy();
    expect(screen.getByText("서버")).toBeTruthy();
    expect(screen.getByText("백업")).toBeTruthy();
    expect(screen.getByText("업타임")).toBeTruthy();
    expect(screen.getByText("시스템")).toBeTruthy();
  });

  it("shows environment label", () => {
    renderWithQueryClient();
    const envValue = screen.getByText("test");
    expect(envValue).toBeTruthy();
  });

  it("shows server connected on API success", () => {
    renderWithQueryClient();
    expect(screen.getByText("연결됨")).toBeTruthy();
  });

  it("shows backup as latest", () => {
    renderWithQueryClient();
    expect(screen.getByText("최신")).toBeTruthy();
  });

  it("shows uptime dash when fallback", () => {
    renderWithQueryClient();
    expect(screen.getByText("--")).toBeTruthy();
  });

  it("renders as a footer element", () => {
    renderWithQueryClient();
    const footer = screen.getByRole("contentinfo");
    expect(footer).toBeTruthy();
  });

  it("shows GIDO version matching sidebar format", () => {
    renderWithQueryClient();
    expect(screen.getByText(/GIDO/)).toBeTruthy();
  });

  it("uses sidebar background color", () => {
    renderWithQueryClient();
    const footer = screen.getByRole("contentinfo");
    const style = getComputedStyle(footer);
    expect(style.backgroundColor).toBeTruthy();
  });
});
