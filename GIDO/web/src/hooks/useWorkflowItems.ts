import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowItems, type WorkflowItemsResponse } from '../api/workflow';

const FALLBACK: WorkflowItemsResponse = { items: [] };

export function useWorkflowItems() {
  const query = useQuery({
    queryKey: ['workflow-items'],
    queryFn: fetchWorkflowItems,
    refetchInterval: 60_000,
  });
  return { ...query, data: query.data ?? FALLBACK, isFallback: !query.data };
}
