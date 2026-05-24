import { useQuery } from '@tanstack/react-query';
import { fetchQualityDashboard, type QualityDashboardResponse } from '../api/quality-dashboard';

const FALLBACK: QualityDashboardResponse = {
  quality_score: 0,
  on_time_delivery: 0,
  satisfaction: 0,
  efficiency: 0,
  defect_rate: 0,
  total_requirements: 0,
  covered_requirements: 0,
  pass_rate: 0,
  compliance_rate: 0,
};

export function useQualityDashboard() {
  const query = useQuery({
    queryKey: ['quality-dashboard'],
    queryFn: fetchQualityDashboard,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
