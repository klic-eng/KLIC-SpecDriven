import { useQuery } from '@tanstack/react-query';
import { fetchSystemResources, type SystemResourcesResponse } from '../api/system';

const FALLBACK: SystemResourcesResponse = {
  cpu_percent: 0,
  memory_percent: 0,
  memory_used_mb: 0,
  memory_total_mb: 0,
  network_mbps: 0,
  uptime_seconds: 0,
  response_time_ms: 0,
};

export function useSystemResources() {
  const query = useQuery({
    queryKey: ['system-resources'],
    queryFn: fetchSystemResources,
    refetchInterval: 60_000,
  });

  return {
    ...query,
    data: query.data ?? FALLBACK,
    isFallback: !query.data,
  };
}
