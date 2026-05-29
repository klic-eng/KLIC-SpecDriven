import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { GateCheckPanel } from "./GateCheckPanel";
import { spec } from "./testUtils";

vi.mock("@/hooks/useSpecs", () => ({ useSpecs: vi.fn() }));
import { useSpecs } from "@/hooks/useSpecs";

describe("GateCheckPanel", () => {
  beforeEach(() => vi.mocked(useSpecs).mockReset());

  it("renders only specs below quality gate", () => {
    vi.mocked(useSpecs).mockReturnValue({
      data: {
        specs: [spec({ id: "low", status: "implemented", quality_score: 72 }), spec({ id: "high", status: "implemented", quality_score: 88 })],
        total: 2,
        filters: { tier: null, status: "implemented", search: null },
      },
    } as never);
    render(<GateCheckPanel />, { wrapper: MemoryRouter });
    expect(screen.getByText("low")).toBeTruthy();
    expect(screen.queryByText("high")).toBeNull();
  });

  it("renders gate checklist", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "implemented", quality_score: 70 })], total: 1, filters: { tier: null, status: "implemented", search: null } } } as never);
    render(<GateCheckPanel />, { wrapper: MemoryRouter });
    for (const label of ["K-TDD-001", "K-SEC-001", "K-LAW_024", "TRUST5 ≥ 80"]) {
      expect(screen.getByText(label)).toBeTruthy();
    }
  });

  it("renders pass empty state when all specs pass", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "implemented", quality_score: 92 })], total: 1, filters: { tier: null, status: "implemented", search: null } } } as never);
    render(<GateCheckPanel />, { wrapper: MemoryRouter });
    expect(screen.getByText("모든 스펙이 품질 게이트를 통과했습니다 ✓")).toBeTruthy();
  });
});
