import { useMutation, useQueryClient } from '@tanstack/react-query';
import { executeAmen } from '../api/amen';
import type { ExecuteAmenRequest } from '../types/amen';

// 코드 생성 실행 훅
export function useExecuteAmen() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (data: ExecuteAmenRequest) => executeAmen(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['amen'] });
    },
  });
}
