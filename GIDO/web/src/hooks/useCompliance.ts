import { useQuery } from '@tanstack/react-query';
import { fetchCompliance } from '../api/compliance';

export function useCompliance() {
  return useQuery({
    queryKey: ['compliance'],
    queryFn: fetchCompliance,
    staleTime: 60 * 60 * 1000,
    gcTime: 2 * 60 * 60 * 1000,
    refetchOnMount: false,
    refetchOnWindowFocus: false,
  });
}
