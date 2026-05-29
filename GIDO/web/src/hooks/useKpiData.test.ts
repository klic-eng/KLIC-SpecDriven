import { describe, it, expect } from "vitest";
import {
  KPI_DEFINITIONS,
  computeKpiValues,
  type KpiInput,
} from "./useKpiData";

/**
 * T3-2 — KPI 8종 데이터 훅
 * fulfills: G-UIR-OV-001
 */

describe("useKpiData", () => {
  it("defines exactly 8 KPI metrics", () => {
    expect(KPI_DEFINITIONS).toHaveLength(8);
  });

  it("each KPI has id, label, icon, unit", () => {
    for (const kpi of KPI_DEFINITIONS) {
      expect(kpi.id).toBeTruthy();
      expect(kpi.label).toBeTruthy();
      expect(kpi.icon).toBeTruthy();
      expect(kpi.unit).toBeDefined();
    }
  });

  it("KPI IDs match spec requirements", () => {
    const ids = KPI_DEFINITIONS.map((k) => k.id);
    expect(ids).toContain("spec-coverage");
    expect(ids).toContain("tdd-pass-rate");
    expect(ids).toContain("compliance-score");
    expect(ids).toContain("quality-gate");
    expect(ids).toContain("active-experiments");
    expect(ids).toContain("security-issues");
    expect(ids).toContain("build-stability");
    expect(ids).toContain("req-drift");
  });

  it("computeKpiValues returns 8 values from input", () => {
    const input: KpiInput = {
      totalRequirements: 100,
      coveredRequirements: 87,
      totalTests: 50,
      passedTests: 47,
      complianceRate: 0.95,
      qualityGatePassed: true,
      activeExperiments: 3,
      securityIssues: 0,
      buildsTotal: 20,
      buildsPassed: 19,
      requirementsDrift: 2,
    };

    const values = computeKpiValues(input);
    expect(values).toHaveLength(8);

    const specCov = values.find((v) => v.id === "spec-coverage");
    expect(specCov?.value).toBe("87.0%");
    expect(specCov?.delta).toBeUndefined();

    const tdd = values.find((v) => v.id === "tdd-pass-rate");
    expect(tdd?.value).toBe("94.0%");

    const sec = values.find((v) => v.id === "security-issues");
    expect(sec?.value).toBe("0");
  });

  it("computeKpiValues handles zero denominators", () => {
    const input: KpiInput = {
      totalRequirements: 0,
      coveredRequirements: 0,
      totalTests: 0,
      passedTests: 0,
      complianceRate: 0,
      qualityGatePassed: false,
      activeExperiments: 0,
      securityIssues: 0,
      buildsTotal: 0,
      buildsPassed: 0,
      requirementsDrift: 0,
    };

    const values = computeKpiValues(input);
    const specCov = values.find((v) => v.id === "spec-coverage");
    expect(specCov?.value).toBe("0.0%");
  });
});
