import { useQuery } from '@tanstack/react-query';
import { fetchSearch } from '../api/search';

export function useSearch(query: string) {
  return useQuery({
    queryKey: ['search', query],
    queryFn: () => fetchSearch(query),
    enabled: query.length > 0,
  });
}
