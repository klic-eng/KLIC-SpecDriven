import { useQuery } from '@tanstack/react-query';
import { fetchEngineLogs, type EngineLogsResponse } from '../api/engines';

const FALLBACK: EngineLogsResponse = { entries: [], total: 0 };

export function useEngineLogs(level?: string) {
  const query = useQuery({
    queryKey: ['engine-logs', level],
    queryFn: () => fetchEngineLogs(level),
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
