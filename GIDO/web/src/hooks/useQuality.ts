import { useQuery } from '@tanstack/react-query';
import { fetchQuality } from '../api/quality';

export function useQuality() {
  return useQuery({
    queryKey: ['quality'],
    queryFn: fetchQuality,
  });
}
