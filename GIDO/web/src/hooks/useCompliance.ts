import { useQuery } from '@tanstack/react-query';
import { fetchCompliance } from '../api/compliance';

export function useCompliance() {
  return useQuery({
    queryKey: ['compliance'],
    queryFn: fetchCompliance,
  });
}
