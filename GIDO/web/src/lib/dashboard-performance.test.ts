import { describe, expect, it } from "vitest";
import {
  buildOverviewPerformanceData,
  OVERVIEW_PERFORMANCE_FALLBACK,
} from "./dashboard-performance";
import type { QualitySnapshot, TrendSummary } from "@/api/quality";

function snapshot(timestamp: number, overrides: Partial<QualitySnapshot> = {}): QualitySnapshot {
  return {
    date: `2026-06-${String(timestamp).padStart(2, "0")}T00:00:00Z`,
    timestamp,
    spec_id: "demo",
    trust_score: 70 + timestamp,
    t_map: 40 + timestamp,
    r_syntax: 0,
    u_std: 0,
    s_sec: 0,
    t_cov: 50 + timestamp,
    ...overrides,
  };
}

function trend(snapshots: QualitySnapshot[]): TrendSummary {
  return {
    spec_id: "demo",
    period_days: 30,
    snapshots,
    latest_score: snapshots.at(-1)?.trust_score ?? 0,
    earliest_score: snapshots[0]?.trust_score ?? 0,
    change_percent: 0,
    trend: "stable",
  };
}

describe("buildOverviewPerformanceData", () => {
  it("uses fallback data when trends are unavailable", () => {
    expect(buildOverviewPerformanceData()).toEqual(OVERVIEW_PERFORMANCE_FALLBACK);
    expect(buildOverviewPerformanceData([])).toEqual(OVERVIEW_PERFORMANCE_FALLBACK);
  });

  it("sorts snapshots and keeps the latest six points", () => {
    const data = buildOverviewPerformanceData([
      trend([snapshot(3), snapshot(1), snapshot(7)]),
      trend([snapshot(4), snapshot(2), snapshot(6), snapshot(5)]),
    ]);

    expect(data.map((point) => point.week)).toEqual([
      "06-02",
      "06-03",
      "06-04",
      "06-05",
      "06-06",
      "06-07",
    ]);
    expect(data.at(-1)).toMatchObject({
      coverage: 47,
      tests: 57,
      quality: 77,
    });
  });

  it("normalizes scores to chart-safe percentage values", () => {
    const data = buildOverviewPerformanceData([
      trend([
        snapshot(1, {
          trust_score: 101.8,
          t_map: -4.4,
          t_cov: 66.4,
        }),
      ]),
    ]);

    expect(data).toEqual([
      {
        week: "06-01",
        coverage: 0,
        tests: 66,
        quality: 100,
      },
    ]);
  });
});
