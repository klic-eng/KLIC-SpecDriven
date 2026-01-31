import { useQuery } from '@tanstack/react-query';
import { fetchConstitution } from '../api/constitution';

// 헌법 준수 현황 훅
export function useConstitution() {
  return useQuery({
    queryKey: ['constitution'],
    queryFn: fetchConstitution,
  });
}
