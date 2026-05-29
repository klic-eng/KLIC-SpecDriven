import { useQuery } from '@tanstack/react-query';
import { fetchEngineConfig, type EngineConfig } from '../api/engines';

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
