import { useQuery } from '@tanstack/react-query';
import { fetchAmen } from '../api/amen';

export function useAmen() {
  return useQuery({
    queryKey: ['amen'],
    queryFn: fetchAmen,
  });
}
