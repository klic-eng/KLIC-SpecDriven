import { useQuery } from '@tanstack/react-query';
import { fetchPhases } from '../api/phases';

export function usePhases() {
  return useQuery({
    queryKey: ['phases'],
    queryFn: fetchPhases,
  });
}
