import { fetchApi } from './client';

export interface KpiItem {
  id: string;
  label: string;
  value: number;
  unit: string;
  delta: number;
  trend: string;
}

export interface KpiResponse {
  kpis: KpiItem[];
}

export function fetchKpi(): Promise<KpiResponse> {
  return fetchApi<KpiResponse>('/kpi');
}
