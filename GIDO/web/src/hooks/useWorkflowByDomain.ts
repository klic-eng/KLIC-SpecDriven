import { useQuery } from '@tanstack/react-query';
import { fetchWorkflowItems } from '../api/workflow';

export function useWorkflowByDomain() {
  const query = useQuery({
    queryKey: ['workflow-items'],
    queryFn: fetchWorkflowItems,
    refetchInterval: 60_000,
    select: (data) => {
      const grouped: Record<string, number> = {};
      for (const item of data.items) {
        const key = item.stage || 'unknown';
        grouped[key] = (grouped[key] || 0) + 1;
      }
      return grouped;
    },
  });
  return { ...query, data: query.data ?? {} };
}
