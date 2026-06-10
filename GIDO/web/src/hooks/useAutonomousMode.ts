import { useQuery } from '@tanstack/react-query';
import { fetchEngineConfig } from '../api/engines';

export function useAutonomousMode() {
  const query = useQuery({
    queryKey: ['engine-config'],
    queryFn: fetchEngineConfig,
    refetchInterval: 60_000,
    select: (data) => data.autonomous_mode,
  });
  return { ...query, data: query.data ?? false, isFallback: query.data === undefined };
}
