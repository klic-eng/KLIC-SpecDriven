import { useQuery } from '@tanstack/react-query';
import { fetchSync } from '../api/sync';

// 동기화 현황 훅
export function useSync() {
  return useQuery({
    queryKey: ['sync'],
    queryFn: fetchSync,
    staleTime: 60 * 60 * 1000,
    gcTime: 2 * 60 * 60 * 1000,
    refetchOnMount: false,
    refetchOnWindowFocus: false,
  });
}
