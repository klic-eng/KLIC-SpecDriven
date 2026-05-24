import { useQuery } from '@tanstack/react-query';
import { fetchProjectTimeline, type ProjectTimelineResponse } from '../api/projects';

const FALLBACK: ProjectTimelineResponse = { months: [] };

export function useProjectTimeline() {
  const query = useQuery({
    queryKey: ['project-timeline'],
    queryFn: fetchProjectTimeline,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
