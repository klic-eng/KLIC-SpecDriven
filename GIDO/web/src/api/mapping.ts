// web/src/api/mapping.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';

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

export const useMappingList = () => {
  return useQuery<MappingSummary[]>({
    queryKey: ['mappings'],
    queryFn: async () => {
      const response = await fetch('/api/mapping/list');
      if (!response.ok) {
        throw new Error(`Failed to fetch mappings: ${response.status}`);
      }
      const data = await response.json();
      return data.mappings;
    },
  });
};

export const useMappingDetail = (specId: string) => {
  return useQuery<MappingDetail>({
    queryKey: ['mapping', specId],
    queryFn: async () => {
      const response = await fetch(`/api/mapping/${specId}`);
      if (!response.ok) {
        throw new Error(`Failed to fetch mapping detail: ${response.status}`);
      }
      return response.json();
    },
    enabled: !!specId,
  });
};

export const useAddMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async (request: AddMappingRequest) => {
      const response = await fetch('/api/mapping/add', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(request),
      });

      if (!response.ok) {
        throw new Error('Failed to add mapping');
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};

export const useRemoveMapping = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async ({ spec_id, file }: { spec_id: string; file: string }) => {
      const response = await fetch('/api/mapping/remove', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ spec_id, file }),
      });

      if (!response.ok) {
        throw new Error('Failed to remove mapping');
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
    },
  });
};
