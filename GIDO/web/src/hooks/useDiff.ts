import { useQuery } from '@tanstack/react-query';
import { fetchDiff } from '../api/diff';

export function useDiff(specId: string) {
  return useQuery({
    queryKey: ['diff', specId],
    queryFn: () => fetchDiff(specId),
    enabled: !!specId,
  });
}
