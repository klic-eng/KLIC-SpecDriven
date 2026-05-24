import { useQuery } from '@tanstack/react-query';
import { fetchEngineMetrics, type EngineMetricsResponse } from '../api/engines';

const FALLBACK: EngineMetricsResponse = {
  tokens: 0,
  tasks: 0,
  inferences: 0,
  latency_ms: 0,
};

export function useEngineMetrics() {
  const query = useQuery({
    queryKey: ['engine-metrics'],
    queryFn: fetchEngineMetrics,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
