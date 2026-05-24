import { useQuery } from '@tanstack/react-query';
import { fetchProjects, type ProjectsResponse } from '../api/projects';

const FALLBACK: ProjectsResponse = { projects: [] };

export function useProjects() {
  const query = useQuery({
    queryKey: ['projects'],
    queryFn: fetchProjects,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
