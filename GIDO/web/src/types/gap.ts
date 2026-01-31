// Gap 분석 관련 타입

export interface GapAnalysisResponse {
  overall_rate: number;
  status: GapStatus;
  specs: SpecGap[];
}

export interface GapStatus {
  complete: number;    // >= 90%
  partial: number;     // 70-89%
  needs_work: number;  // < 70%
}

export interface SpecGap {
  id: string;
  title: string;
  match_rate: number;
  implemented: number;
  total: number;
  missing_requirements: string[];
}
