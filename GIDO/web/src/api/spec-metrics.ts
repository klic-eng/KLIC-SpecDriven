import { fetchApi } from './client';

export interface TierDistribution {
  mvp: number;
  core: number;
  product: number;
  rfp: number;
}

export interface SpecMetricsResponse {
  total: number;
  approved: number;
  in_review: number;
  draft: number;
  closed: number;
  compliance_rate: number;
  quality_score: number;
  tier_distribution: TierDistribution;
}

export function fetchSpecMetrics(): Promise<SpecMetricsResponse> {
  return fetchApi<SpecMetricsResponse>('/specs/metrics');
}
