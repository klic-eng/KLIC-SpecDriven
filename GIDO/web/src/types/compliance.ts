// AI 준법성 관련 타입

export interface ComplianceResponse {
  overall_score: number;
  checks: ComplianceCheck[];
  pii_findings: PiiFinding[];
  deepfake_risk: DeepfakeRisk;
}

export interface ComplianceCheck {
  id: string;
  name: string;
  status: 'pass' | 'warning' | 'fail';
  description: string;
}

export interface PiiFinding {
  file: string;
  line: number;
  type: string;
  severity: 'low' | 'medium' | 'high';
}

export interface DeepfakeRisk {
  level: 'low' | 'medium' | 'high';
  score: number;
  factors: string[];
}
