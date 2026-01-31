import { useQuery } from '@tanstack/react-query';
import { fetchImpact } from '../api/impact';

export function useImpact(specId: string) {
  return useQuery({
    queryKey: ['impact', specId],
    queryFn: () => fetchImpact(specId),
    enabled: !!specId,
  });
}
