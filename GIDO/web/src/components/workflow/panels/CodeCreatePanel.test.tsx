import { describe, it, expect, vi, beforeEach } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { CodeCreatePanel } from "./CodeCreatePanel";
import { spec } from "./testUtils";

vi.mock("@/hooks/useSpecs", () => ({ useSpecs: vi.fn() }));
import { useSpecs } from "@/hooks/useSpecs";

describe("CodeCreatePanel", () => {
  beforeEach(() => vi.mocked(useSpecs).mockReset());

  it("renders approved specs queue", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec()], total: 1, filters: { tier: null, status: "approved", search: null } } } as never);
    render(<CodeCreatePanel onTrigger={vi.fn()} />, { wrapper: MemoryRouter });
    expect(screen.getByTestId("code-create-panel")).toBeTruthy();
    expect(screen.getByText("spec-a")).toBeTruthy();
    expect(screen.getByText("TDD 먼저: K-TDD-001 · 테스트 없이 머지 금지")).toBeTruthy();
  });

  it("does not render synthetic implementation duration", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec()], total: 1, filters: { tier: null, status: "approved", search: null } } } as never);
    render(<CodeCreatePanel onTrigger={vi.fn()} />, { wrapper: MemoryRouter });

    expect(screen.getByText("예상 소요")).toBeTruthy();
    expect(screen.getByText("--")).toBeTruthy();
    expect(screen.queryByText("4h")).toBeNull();
  });

  it("renders empty state", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [], total: 0, filters: { tier: null, status: "approved", search: null } } } as never);
    render(<CodeCreatePanel onTrigger={vi.fn()} />, { wrapper: MemoryRouter });
    expect(screen.getByText(/구현 대기 스펙이 없습니다/)).toBeTruthy();
  });

  it("calls start-impl trigger", () => {
    const onTrigger = vi.fn();
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec()], total: 1, filters: { tier: null, status: "approved", search: null } } } as never);
    render(<CodeCreatePanel onTrigger={onTrigger} />, { wrapper: MemoryRouter });
    fireEvent.click(screen.getByText("구현 시작"));
    expect(onTrigger).toHaveBeenCalledWith("start-impl", "spec-a");
  });
});
