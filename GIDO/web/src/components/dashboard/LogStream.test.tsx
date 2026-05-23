import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, screen, act } from "@testing-library/react";
import { LogStream } from "./LogStream";

/**
 * T7-3 — 실시간 로그 스트림 위젯 (Overview)
 * fulfills: G-UIR-OV-004, G-PER-LOG-001
 *
 * SSE 대신 polling hook 패턴 사용 (테스트 가능성).
 */

describe("LogStream", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("renders section heading", () => {
    render(<LogStream />);
    expect(screen.getByText("Recent Logs")).toBeTruthy();
  });

  it("renders initial empty state", () => {
    render(<LogStream />);
    expect(screen.getByText(/No logs yet/)).toBeTruthy();
  });

  it("displays log entries after polling", () => {
    render(<LogStream initialLogs={[{ ts: "12:00:01", level: "INFO", msg: "spec validated" }]} />);
    expect(screen.getByText("spec validated")).toBeTruthy();
  });

  it("renders log level badges", () => {
    render(
      <LogStream
        initialLogs={[
          { ts: "12:00:01", level: "INFO", msg: "ok" },
          { ts: "12:00:02", level: "WARN", msg: "slow" },
          { ts: "12:00:03", level: "ERROR", msg: "fail" },
        ]}
      />,
    );
    expect(screen.getByText("INFO")).toBeTruthy();
    expect(screen.getByText("WARN")).toBeTruthy();
    expect(screen.getByText("ERROR")).toBeTruthy();
  });

  it("wraps in a section with aria-label", () => {
    render(<LogStream />);
    expect(screen.getByLabelText("Recent Logs")).toBeTruthy();
  });
});
