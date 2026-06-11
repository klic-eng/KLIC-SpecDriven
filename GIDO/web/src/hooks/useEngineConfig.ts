import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { fetchEngineConfig, updateEngineConfig, type EngineConfig, type EngineConfigUpdate } from '../api/engines';

const FALLBACK: EngineConfig = {
  model: 'claude-sonnet-4-6',
  temperature: 0.7,
  max_tokens: 4096,
  autonomous_mode: false,
};

export function useEngineConfig() {
  const query = useQuery({
    queryKey: ['engine-config'],
    queryFn: fetchEngineConfig,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}

export function useUpdateEngineConfig() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (update: EngineConfigUpdate) => updateEngineConfig(update),
    onSuccess: (response) => {
      if (response.config) {
        queryClient.setQueryData(['engine-config'], response.config);
      }
    },
  });
}
