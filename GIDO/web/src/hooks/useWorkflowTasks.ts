import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowTasks, type WorkflowTasksResponse } from '../api/workflow';

const FALLBACK: WorkflowTasksResponse = { tasks: [] };

export function useWorkflowTasks() {
  const query = useQuery({
    queryKey: ['workflow-tasks'],
    queryFn: fetchWorkflowTasks,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
