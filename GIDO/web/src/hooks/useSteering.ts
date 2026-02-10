import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { fetchSteering, updateSteering, generatePreSteering } from '../api/steering';

export function useSteering(specId: string) {
  return useQuery({
    queryKey: ['steering', specId],
    queryFn: () => fetchSteering(specId),
    enabled: !!specId,
  });
}

export function useUpdateSteering(specId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (content: string) => updateSteering(specId, content),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['steering', specId] });
    },
  });
}

export function useGeneratePreSteering(specId: string) {
  return useMutation({
    mutationFn: () => generatePreSteering(specId),
  });
}
