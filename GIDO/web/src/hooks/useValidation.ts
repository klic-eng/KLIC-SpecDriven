import { useQuery } from '@tanstack/react-query';
import { fetchValidation } from '../api/validation';

export function useValidation() {
  return useQuery({
    queryKey: ['validation'],
    queryFn: fetchValidation,
  });
}
