// 위반 심각도
export type Severity = 'absolute' | 'critical' | 'high' | 'medium' | 'low' | 'error' | 'warning' | 'info';

// 헌법 규칙
export interface ConstitutionRule {
  id: string;
  category: string;
  description: string;
  severity: Severity;
  compliant: boolean;
}

// 헌법 위반
export interface Violation {
  rule_id: string;
  spec_id: string;
  message: string;
  severity: Severity;
  file?: string;
  line?: number;
}

// 헌법 준수 현황
export interface ConstitutionStatus {
  rate: number;
  total_rules: number;
  compliant_rules: number;
  violations: number;
  warnings: number;
}

// 헌법 응답
export interface ConstitutionResponse {
  status: ConstitutionStatus;
  rules: ConstitutionRule[];
  violations: Violation[];
}
