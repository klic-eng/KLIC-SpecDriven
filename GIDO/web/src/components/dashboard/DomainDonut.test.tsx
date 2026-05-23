import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { DomainDonut } from "./DomainDonut";

/**
 * T7-2 — 도메인별 프로젝트 도넛 차트 (Overview)
 * fulfills: G-UIR-OV-003
 */

const DOMAINS = ["IT", "공공", "금융", "의료", "제조", "건설"] as const;

const SAMPLE_DATA = [
  { domain: "IT", count: 5 },
  { domain: "공공", count: 3 },
  { domain: "금융", count: 2 },
  { domain: "의료", count: 1 },
  { domain: "제조", count: 1 },
  { domain: "건설", count: 0 },
];

describe("DomainDonut", () => {
  it("renders section heading", () => {
    render(<DomainDonut data={SAMPLE_DATA} />);
    expect(screen.getByText("Domain Distribution")).toBeTruthy();
  });

  it("renders all domain labels with counts", () => {
    render(<DomainDonut data={SAMPLE_DATA} />);
    for (const d of SAMPLE_DATA) {
      if (d.count > 0) {
        expect(screen.getByText(new RegExp(`${d.domain}.*${d.count}`))).toBeTruthy();
      }
    }
  });

  it("renders an SVG donut chart", () => {
    render(<DomainDonut data={SAMPLE_DATA} />);
    const svg = document.querySelector("svg");
    expect(svg).toBeTruthy();
  });

  it("wraps in a section with aria-label", () => {
    render(<DomainDonut data={SAMPLE_DATA} />);
    const section = screen.getByLabelText("Domain Distribution");
    expect(section).toBeTruthy();
  });
});
