import { useQuery } from '@tanstack/react-query';
import { fetchQualityByCategory, type QualityByCategoryResponse } from '../api/quality-dashboard';

const FALLBACK: QualityByCategoryResponse = { categories: [] };

export function useQualityByCategory() {
  const query = useQuery({
    queryKey: ['quality-by-category'],
    queryFn: fetchQualityByCategory,
    staleTime: 60 * 60 * 1000,
    gcTime: 2 * 60 * 60 * 1000,
    refetchOnMount: false,
    refetchOnWindowFocus: false,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
