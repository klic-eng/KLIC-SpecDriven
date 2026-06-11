import type { QualitySnapshot, TrendSummary } from "@/api/quality";

export interface OverviewPerformancePoint {
  week: string;
  coverage: number;
  tests: number;
  quality: number;
}

export function buildOverviewPerformanceData(trends?: TrendSummary[] | null): OverviewPerformancePoint[] {
  const snapshots = (trends ?? [])
    .flatMap((trend) => trend.snapshots)
    .filter(isValidSnapshot)
    .sort((a, b) => a.timestamp - b.timestamp)
    .slice(-6);

  if (snapshots.length === 0) {
    return [];
  }

  return snapshots.map((snapshot, index) => ({
    week: formatSnapshotLabel(snapshot.date, index),
    coverage: normalizeScore(snapshot.t_map),
    tests: normalizeScore(snapshot.t_cov),
    quality: normalizeScore(snapshot.trust_score),
  }));
}

function isValidSnapshot(snapshot: QualitySnapshot): boolean {
  return Number.isFinite(snapshot.timestamp)
    && Number.isFinite(snapshot.t_map)
    && Number.isFinite(snapshot.t_cov)
    && Number.isFinite(snapshot.trust_score);
}

function normalizeScore(score: number): number {
  return Math.round(Math.min(Math.max(score, 0), 100));
}

function formatSnapshotLabel(date: string, index: number): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(date);
  return match ? `${match[2]}-${match[3]}` : `W${index + 1}`;
}
