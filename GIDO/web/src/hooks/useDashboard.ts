import { useQuery } from '@tanstack/react-query';
import { fetchDashboard } from '../api/dashboard';
import type { DashboardResponse } from '../types/dashboard';

const FALLBACK: DashboardResponse = {
  project: { name: '', specs_count: 0, requirements_count: 0 },
  compliance: { rate: 0, violations: 0, warnings: 0 },
  sync: { rate: 0, implemented: 0, missing: 0 },
  tiers: { mvp: 0, core: 0, product: 0, rfp: 0 },
  categories: {},
  recent_specs: [],
};

// 대시보드 훅
export function useDashboard() {
  const query = useQuery({
    queryKey: ['dashboard'],
    queryFn: fetchDashboard,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
