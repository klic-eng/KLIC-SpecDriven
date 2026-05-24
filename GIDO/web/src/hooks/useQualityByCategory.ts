import { useQuery } from '@tanstack/react-query';
import { fetchQualityByCategory, type QualityByCategoryResponse } from '../api/quality-dashboard';

const FALLBACK: QualityByCategoryResponse = { categories: [] };

export function useQualityByCategory() {
  const query = useQuery({
    queryKey: ['quality-by-category'],
    queryFn: fetchQualityByCategory,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
