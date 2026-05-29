import { useQuery } from '@tanstack/react-query';
import { fetchImpact } from '../api/impact';

export function useImpact(specId: string) {
  return useQuery({
    queryKey: ['impact', specId],
    queryFn: () => fetchImpact(specId),
    enabled: !!specId,
    staleTime: 60 * 60 * 1000,
    gcTime: 2 * 60 * 60 * 1000,
    refetchOnMount: false,
    refetchOnWindowFocus: false,
    placeholderData: (previous) => previous,
  });
}
