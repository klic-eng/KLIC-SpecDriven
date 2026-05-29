import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowPipeline, type WorkflowPipelineResponse } from '../api/workflow';

const FALLBACK: WorkflowPipelineResponse = { stages: [] };

export function useWorkflowPipeline() {
  const query = useQuery({
    queryKey: ['workflow-pipeline'],
    queryFn: fetchWorkflowPipeline,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
