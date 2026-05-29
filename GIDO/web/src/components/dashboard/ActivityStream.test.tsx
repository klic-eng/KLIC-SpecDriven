import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { ActivityStream } from "./ActivityStream";

/**
 * T9-2 — 활동 스트림 위젯 (Overview)
 * fulfills: G-UIR-OV-005
 */

const SAMPLE_ACTIVITIES = [
  { id: "1", action: "spec validate", target: "user-auth", ts: "2m ago" },
  { id: "2", action: "test passed", target: "42 tests", ts: "5m ago" },
  { id: "3", action: "quality check", target: "PASS", ts: "12m ago" },
];

describe("ActivityStream", () => {
  it("renders section heading", () => {
    render(<ActivityStream activities={SAMPLE_ACTIVITIES} />);
    expect(screen.getByText("Activity")).toBeTruthy();
  });

  it("renders all activity entries", () => {
    render(<ActivityStream activities={SAMPLE_ACTIVITIES} />);
    expect(screen.getByText(/spec validate/)).toBeTruthy();
    expect(screen.getByText(/test passed/)).toBeTruthy();
    expect(screen.getByText(/quality check/)).toBeTruthy();
  });

  it("renders timestamps for each entry", () => {
    render(<ActivityStream activities={SAMPLE_ACTIVITIES} />);
    expect(screen.getByText("2m ago")).toBeTruthy();
    expect(screen.getByText("5m ago")).toBeTruthy();
  });

  it("shows empty state when no activities", () => {
    render(<ActivityStream activities={[]} />);
    expect(screen.getByText(/No recent activity/)).toBeTruthy();
  });
});
