import type { SpecSummary } from './spec';

// 프로젝트 정보
export interface ProjectInfo {
  name: string;
  specs_count: number;
  requirements_count: number;
}

// 준수 현황
export interface ComplianceInfo {
  rate: number;
  violations: number;
  warnings: number;
}

// 동기화 현황
export interface SyncInfo {
  rate: number;
  implemented: number;
  missing: number;
}

// 티어별 분포
export interface TierDistribution {
  mvp: number;
  core: number;
  product: number;
  rfp: number;
}

// 카테고리별 분포
export interface CategoryDistribution {
  [key: string]: number;
}

// 대시보드 응답
export interface DashboardResponse {
  project: ProjectInfo;
  compliance: ComplianceInfo;
  sync: SyncInfo;
  tiers: TierDistribution;
  categories: CategoryDistribution;
  recent_specs: SpecSummary[];
}
