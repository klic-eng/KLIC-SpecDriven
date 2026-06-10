// web/src/api/mapping.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { fetchApi, fetchApiVoid } from './client';

export interface MappingSummary {
  spec_id: string;
  file_count: number;
  function_count: number;
  rule_count: number;
}

export interface MappingDetail {
  spec_id: string;
  files: string[];
  functions: string[];
  tests: string[];
  quality_rules: string[];
}

export interface AddMappingRequest {
  spec_id: string;
  file: string;
  rules?: string[];
}

export interface ScanResult {
  file: string;
  functions: string[];
}

export async function scanMappings(): Promise<ScanResult[]> {
  return fetchApi<ScanResult[]>('/mapping/scan');
}

export const useMappingList = () => {
  return useQuery<MappingSummary[]>({
    queryKey: ['mappings'],
    queryFn: async () => {
      const data = await fetchApi<{ mappings: MappingSummary[] }>('/mapping/list');
      return data.mappings;
    },
  });
};

export const useMappingDetail = (specId: string) => {
  return useQuery<MappingDetail>({
    queryKey: ['mapping', specId],
    queryFn: () => fetchApi<MappingDetail>(`/mapping/${encodeURIComponent(specId)}`),
    enabled: !!specId,
  });
};

export const useAddMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (request: AddMappingRequest) =>
      fetchApiVoid('/mapping/add', {
        method: 'POST',
        body: JSON.stringify(request),
      }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};

export const useRemoveMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ spec_id, file }: { spec_id: string; file: string }) =>
      fetchApiVoid('/mapping/remove', {
        method: 'POST',
        body: JSON.stringify({ spec_id, file }),
      }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};
