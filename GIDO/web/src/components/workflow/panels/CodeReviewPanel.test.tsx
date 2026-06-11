import { describe, it, expect, vi, beforeEach } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { CodeReviewPanel } from "./CodeReviewPanel";
import { spec } from "./testUtils";

vi.mock("@/hooks/useSpecs", () => ({ useSpecs: vi.fn() }));
import { useSpecs } from "@/hooks/useSpecs";

describe("CodeReviewPanel", () => {
  beforeEach(() => vi.mocked(useSpecs).mockReset());

  it("renders review specs queue", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "review" })], total: 1, filters: { tier: null, status: "review", search: null } } } as never);
    render(<CodeReviewPanel onTrigger={vi.fn()} />);
    expect(screen.getByTestId("code-review-panel")).toBeTruthy();
    expect(screen.getByText("spec-a")).toBeTruthy();
    expect(screen.getByText("EARS 표기법 준수 · RFC 2119 키워드 확인")).toBeTruthy();
  });

  it("does not render synthetic review duration", () => {
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "review" })], total: 1, filters: { tier: null, status: "review", search: null } } } as never);
    render(<CodeReviewPanel onTrigger={vi.fn()} />);

    expect(screen.getByText("평균 소요")).toBeTruthy();
    expect(screen.getByText("--")).toBeTruthy();
    expect(screen.queryByText("2h")).toBeNull();
  });

  it("calls approve trigger", () => {
    const onTrigger = vi.fn();
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "review" })], total: 1, filters: { tier: null, status: "review", search: null } } } as never);
    render(<CodeReviewPanel onTrigger={onTrigger} />);
    fireEvent.click(screen.getByText("승인"));
    expect(onTrigger).toHaveBeenCalledWith("approve", "spec-a");
  });

  it("calls request-changes trigger", () => {
    const onTrigger = vi.fn();
    vi.mocked(useSpecs).mockReturnValue({ data: { specs: [spec({ status: "review" })], total: 1, filters: { tier: null, status: "review", search: null } } } as never);
    render(<CodeReviewPanel onTrigger={onTrigger} />);
    fireEvent.click(screen.getByText("변경 요청"));
    expect(onTrigger).toHaveBeenCalledWith("request-changes", "spec-a");
  });
});
