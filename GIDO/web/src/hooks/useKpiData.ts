/**
 * KPI 8종 데이터 모델 + 계산 로직
 *
 * fulfills: G-UIR-OV-001
 * 스펙 커버리지, TDD 패스율, 컴플라이언스, 품질 게이트,
 * 진행 중 실험, 보안 이슈, 빌드 안정성, 요구사항 드리프트
 */

export interface KpiDefinition {
  id: string;
  label: string;
  icon: string;
  unit: string;
}

export interface KpiValue {
  id: string;
  label: string;
  value: string;
  delta?: string;
  icon: string;
}

export interface KpiInput {
  totalRequirements: number;
  coveredRequirements: number;
  totalTests: number;
  passedTests: number;
  complianceRate: number;
  qualityGatePassed: boolean;
  activeExperiments: number;
  securityIssues: number;
  buildsTotal: number;
  buildsPassed: number;
  requirementsDrift: number;
}

export const KPI_DEFINITIONS: readonly KpiDefinition[] = [
  { id: "spec-coverage", label: "Spec Coverage", icon: "FileCheck", unit: "%" },
  { id: "tdd-pass-rate", label: "TDD Pass Rate", icon: "FlaskConical", unit: "%" },
  { id: "compliance-score", label: "Compliance", icon: "Shield", unit: "%" },
  { id: "quality-gate", label: "Quality Gate", icon: "CheckCircle", unit: "" },
  { id: "active-experiments", label: "Active Experiments", icon: "FlaskConical", unit: "" },
  { id: "security-issues", label: "Security Issues", icon: "ShieldAlert", unit: "" },
  { id: "build-stability", label: "Build Stability", icon: "Hammer", unit: "%" },
  { id: "req-drift", label: "Req Drift", icon: "TrendingUp", unit: "" },
] as const;

function pct(numerator: number, denominator: number): string {
  if (denominator === 0) return "0%";
  return `${((numerator / denominator) * 100).toFixed(1).replace(/\.0$/, "")}%`;
}

export function computeKpiValues(input: KpiInput): KpiValue[] {
  const rawValues: { id: string; value: string }[] = [
    { id: "spec-coverage", value: pct(input.coveredRequirements, input.totalRequirements) },
    { id: "tdd-pass-rate", value: pct(input.passedTests, input.totalTests) },
    { id: "compliance-score", value: `${Math.round(input.complianceRate * 100)}%` },
    { id: "quality-gate", value: input.qualityGatePassed ? "PASS" : "FAIL" },
    { id: "active-experiments", value: String(input.activeExperiments) },
    { id: "security-issues", value: String(input.securityIssues) },
    { id: "build-stability", value: pct(input.buildsPassed, input.buildsTotal) },
    { id: "req-drift", value: String(input.requirementsDrift) },
  ];

  return rawValues.map((rv) => {
    const def = KPI_DEFINITIONS.find((d) => d.id === rv.id)!;
    return { id: rv.id, label: def.label, value: rv.value, icon: def.icon };
  });
}
