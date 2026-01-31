import { useQuery } from '@tanstack/react-query';
import { fetchDashboard } from '../api/dashboard';

// 대시보드 훅
export function useDashboard() {
  return useQuery({
    queryKey: ['dashboard'],
    queryFn: fetchDashboard,
  });
}
