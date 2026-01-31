import { useQuery } from '@tanstack/react-query';
import { fetchSpecs, fetchSpec } from '../api/specs';
import type { SpecFilters } from '../types/spec';

// 스펙 목록 훅
export function useSpecs(filters?: SpecFilters) {
  return useQuery({
    queryKey: ['specs', filters],
    queryFn: () => fetchSpecs(filters),
  });
}

// 스펙 상세 훅
export function useSpec(id: string) {
  return useQuery({
    queryKey: ['spec', id],
    queryFn: () => fetchSpec(id),
    enabled: !!id,
  });
}
