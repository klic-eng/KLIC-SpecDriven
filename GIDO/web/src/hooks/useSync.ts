import { useQuery } from '@tanstack/react-query';
import { fetchSync } from '../api/sync';

// 동기화 현황 훅
export function useSync() {
  return useQuery({
    queryKey: ['sync'],
    queryFn: fetchSync,
  });
}
