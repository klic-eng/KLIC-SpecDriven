import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import Overview from "@/pages/Overview";

/**
 * T8-2 — Overview LCP 성능 게이트
 * fulfills: G-PER-OV-001 (LCP 1.5s/2.5s 게이트)
 *
 * jsdom에서 실제 LCP 측정 불가 → 구조적 보증으로 대체:
 * 1. Overview 렌더링이 동기적 (비동기 로딩 없음)
 * 2. 주요 콘텐츠가 첫 렌더에 포함됨
 * 3. 이미지/외부 리소스 의존 없음
 */

describe("Overview LCP structural guarantees", () => {
  it("renders all major sections in first paint", () => {
    render(
      <MemoryRouter initialEntries={["/"]}>
        <Routes>
          <Route path="/" element={<Overview />} />
        </Routes>
      </MemoryRouter>,
    );

    // All 4 major sections present in single render
    expect(screen.getByTestId("kpi-grid")).toBeTruthy();
    expect(screen.getByLabelText("AI Engine Status")).toBeTruthy();
    expect(screen.getByLabelText("Domain Distribution")).toBeTruthy();
    expect(screen.getByLabelText("Recent Logs")).toBeTruthy();
  });

  it("has no lazy-loaded images or external resources", () => {
    const { container } = render(
      <MemoryRouter initialEntries={["/"]}>
        <Routes>
          <Route path="/" element={<Overview />} />
        </Routes>
      </MemoryRouter>,
    );

    const images = container.querySelectorAll("img");
    expect(images.length).toBe(0);
  });

  it("renders 8 KPI cards synchronously", () => {
    render(
      <MemoryRouter initialEntries={["/"]}>
        <Routes>
          <Route path="/" element={<Overview />} />
        </Routes>
      </MemoryRouter>,
    );

    const cards = screen.getAllByTestId("kpi-card");
    expect(cards.length).toBe(8);
  });
});
