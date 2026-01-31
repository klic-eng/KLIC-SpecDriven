// 검증 관련 타입

export interface ValidationResponse {
  status: ValidationStatus;
  specs: SpecValidation[];
  rfc2119_stats: Rfc2119Stats;
}

export interface ValidationStatus {
  total_specs: number;
  valid_specs: number;
  invalid_specs: number;
  errors: number;
  warnings: number;
}

export interface SpecValidation {
  id: string;
  title: string;
  valid: boolean;
  errors: ValidationError[];
  warnings: ValidationWarning[];
}

export interface ValidationError {
  line: number;
  message: string;
  suggestion?: string;
}

export interface ValidationWarning {
  line: number;
  message: string;
}

export interface Rfc2119Stats {
  must: number;
  shall: number;
  should: number;
  may: number;
  must_not: number;
  shall_not: number;
  should_not: number;
}
