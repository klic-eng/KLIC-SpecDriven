import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowMetrics, type WorkflowMetricsResponse } from '../api/workflow';

const FALLBACK: WorkflowMetricsResponse = {
  total_workflows: 0,
  active_tasks: 0,
  completion_rate: 0,
  avg_duration_hours: 0,
};

export function useWorkflowMetrics() {
  const query = useQuery({
    queryKey: ['workflow-metrics'],
    queryFn: fetchWorkflowMetrics,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
