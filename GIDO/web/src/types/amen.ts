// 코드 생성 (Amen) 관련 타입

export interface AmenResponse {
  generations: AmenGeneration[];
  total_generations: number;
  total_files_generated: number;
}

export interface AmenGeneration {
  id: string;
  spec_id: string;
  spec_title: string;
  created_at: string;
  status: 'success' | 'partial' | 'failed';
  files_generated: GeneratedFile[];
  tests_generated: number;
  tests_passed: number;
}

export interface GeneratedFile {
  path: string;
  lines: number;
  type: 'source' | 'test' | 'config';
}

// 코드 생성 실행 요청
export interface ExecuteAmenRequest {
  spec_id: string;
  mode: 'full' | 'tests_only' | 'impl_only';
  dry_run?: boolean;
}

// 헌법 준수 검증 결과
export interface ConstitutionCheck {
  rule_id: string;
  rule: string;
  severity: 'critical' | 'high' | 'medium' | 'low';
  compliant: boolean;
  message?: string;
}

export interface ComplianceResult {
  passed: boolean;
  total_rules: number;
  passed_rules: number;
  failed_rules: number;
  checks: ConstitutionCheck[];
}

// 코드 생성 실행 응답
export interface ExecuteAmenResponse {
  success: boolean;
  generation_id: string;
  message: string;
  result?: AmenGeneration;
  compliance?: ComplianceResult;
}
