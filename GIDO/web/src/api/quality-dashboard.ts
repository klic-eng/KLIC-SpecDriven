import { fetchApi } from './client';

export interface QualityDashboardResponse {
  quality_score: number;
  on_time_delivery: number;
  satisfaction: number;
  efficiency: number;
  defect_rate: number;
  total_requirements: number;
  covered_requirements: number;
  pass_rate: number;
  compliance_rate: number;
}

export interface QualityCategoryScore {
  name: string;
  score: number;
  violation_count: number;
  spec_count: number;
}

export interface QualityByCategoryResponse {
  categories: QualityCategoryScore[];
}

export function fetchQualityDashboard(): Promise<QualityDashboardResponse> {
  return fetchApi<QualityDashboardResponse>('/quality/dashboard');
}

export function fetchQualityByCategory(): Promise<QualityByCategoryResponse> {
  return fetchApi<QualityByCategoryResponse>('/quality/by-category');
}

export function syncQualityDashboard(): Promise<QualityDashboardResponse> {
  return fetchApi<QualityDashboardResponse>('/quality/sync', { method: 'POST' });
}
