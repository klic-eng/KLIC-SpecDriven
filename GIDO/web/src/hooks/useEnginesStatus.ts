import { useQuery } from '@tanstack/react-query';
import { fetchEnginesStatus, type EnginesStatusResponse } from '../api/engines';

const FALLBACK: EnginesStatusResponse = { engines: [] };

export function useEnginesStatus() {
  const query = useQuery({
    queryKey: ['engines-status'],
    queryFn: fetchEnginesStatus,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
