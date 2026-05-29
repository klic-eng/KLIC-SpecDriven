import type { SpecSummary } from "@/types/spec";

export function spec(overrides: Partial<SpecSummary> = {}): SpecSummary {
  return {
    id: "spec-a",
    title: "Spec A",
    tier: "core",
    status: "approved",
    priority: "high",
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
    tags: ["api"],
    requirements: { total: 4, mvp: 1, core: 3, product: 0, rfp: 0 },
    quality_score: 72,
    ...overrides,
  };
}
