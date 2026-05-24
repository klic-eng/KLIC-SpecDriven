import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowItems } from '../api/workflow';

export function useWorkflowAlerts() {
  const query = useQuery({
    queryKey: ['workflow-items'],
    queryFn: fetchWorkflowItems,
    refetchInterval: 60_000,
    select: (data) => data.items.filter(
      (item) => item.status === 'review' || item.status === 'draft'
    ),
  });
  return { ...query, data: query.data ?? [] };
}
