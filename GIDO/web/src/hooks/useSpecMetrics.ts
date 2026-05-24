import { useQuery } from '@tanstack/react-query';
import { fetchSpecMetrics, type SpecMetricsResponse } from '../api/spec-metrics';

const FALLBACK: SpecMetricsResponse = {
  total: 0,
  approved: 0,
  in_review: 0,
  draft: 0,
  closed: 0,
  compliance_rate: 0,
  quality_score: 0,
  tier_distribution: { mvp: 0, core: 0, product: 0, rfp: 0 },
};

export function useSpecMetrics() {
  const query = useQuery({
    queryKey: ['spec-metrics'],
    queryFn: fetchSpecMetrics,
    refetchInterval: 60_000,
  });

  return {
    ...query,
    data: query.data ?? FALLBACK,
    isFallback: !query.data,
  };
}
