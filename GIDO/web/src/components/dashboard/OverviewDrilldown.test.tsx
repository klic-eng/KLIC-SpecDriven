import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import Overview from "@/pages/Overview";

const qc = new QueryClient({
  defaultOptions: { queries: { retry: false } },
});

/**
 * T7-4 — Overview → Workflow 드릴다운 라우팅
 * fulfills: G-UIR-WF-003 (단계 카드 클릭 → /workflow/{stage} 이동)
 */

function renderOverview(path: string) {
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <Routes>
          <Route path="/" element={<Overview />} />
        </Routes>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("Overview drilldown", () => {
  it("WorkflowStrip stage cards are links to /workflow/:stage", () => {
    renderOverview("/");
    const links = screen.getAllByRole("link");
    const hrefs = links.map((a) => a.getAttribute("href"));
    expect(hrefs).toContain("/workflow/brainstorm");
    expect(hrefs).toContain("/workflow/code-ship");
  });

  it("renders Performance Over Time chart", () => {
    renderOverview("/");
    expect(screen.getByText("성능 추이")).toBeTruthy();
  });

  it("renders donut charts for status/priority/category", () => {
    renderOverview("/");
    expect(screen.getByText("상태별")).toBeTruthy();
    expect(screen.getByText("우선순위별")).toBeTruthy();
    expect(screen.getByText("카테고리별")).toBeTruthy();
  });

  it("renders data table with searchable input", () => {
    renderOverview("/");
    expect(screen.getByTestId("data-table")).toBeTruthy();
  });
});
