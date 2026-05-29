import { useQuery } from '@tanstack/react-query';
import { fetchProjectMetrics, type ProjectMetricsResponse } from '../api/projects';

const FALLBACK: ProjectMetricsResponse = {
  total_projects: 0,
  active_members: 0,
  tasks_due_today: 0,
  sprint_capacity: 0,
};

export function useProjectMetrics() {
  const query = useQuery({
    queryKey: ['project-metrics'],
    queryFn: fetchProjectMetrics,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
