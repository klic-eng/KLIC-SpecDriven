import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { fetchQualityDashboard, syncQualityDashboard, type QualityDashboardResponse } from '../api/quality-dashboard';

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
    staleTime: 60 * 60 * 1000,
    gcTime: 2 * 60 * 60 * 1000,
    refetchOnMount: false,
    refetchOnWindowFocus: false,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}

export function useQualitySync() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: syncQualityDashboard,
    onSuccess: (data) => {
      queryClient.setQueryData(['quality-dashboard'], data);
      void queryClient.invalidateQueries({ queryKey: ['quality-by-category'] });
      void queryClient.invalidateQueries({ queryKey: ['spec-metrics'] });
      void queryClient.invalidateQueries({ queryKey: ['sync'] });
    },
  });
}
