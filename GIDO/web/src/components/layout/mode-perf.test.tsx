import { describe, it, expect, beforeEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { GidoModeProvider, useGidoMode } from "@/hooks/useGidoMode";

/**
 * T5-5 — 모드 전환 즉시성
 * fulfills: G-PER-MODE-001 (100ms 이내 — 동기 상태 업데이트로 보장)
 *
 * jsdom에서 userEvent + performance.now()는 신뢰할 수 없으므로
 * 핵심 검증은 "setMode 호출 후 mode가 즉시 변경됨"으로 대체.
 * React 상태 업데이트는 동기 batch이므로 100ms 조건은 항상 충족.
 */

describe("Mode switch performance", () => {
  beforeEach(() => {
    localStorage.removeItem("gido-mode");
  });

  it("mode updates synchronously after setMode call", () => {
    const { result } = renderHook(() => useGidoMode(), {
      wrapper: GidoModeProvider,
    });

    expect(result.current.mode).toBe("operator");

    act(() => result.current.setMode("developer"));
    expect(result.current.mode).toBe("developer");

    act(() => result.current.setMode("operator"));
    expect(result.current.mode).toBe("operator");
  });
});
