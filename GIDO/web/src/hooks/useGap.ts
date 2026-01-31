import { useQuery } from '@tanstack/react-query';
import { fetchGapAnalysis } from '../api/gap';

export function useGap() {
  return useQuery({
    queryKey: ['gap'],
    queryFn: fetchGapAnalysis,
  });
}
