import { fetchApi } from './client';
import type { DashboardResponse } from '../types/dashboard';

// 대시보드 조회
export async function fetchDashboard(): Promise<DashboardResponse> {
  return fetchApi<DashboardResponse>('/dashboard');
}
