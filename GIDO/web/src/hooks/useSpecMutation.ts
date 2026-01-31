import { useMutation, useQueryClient } from '@tanstack/react-query';
import { createSpec, updateSpec, deleteSpec } from '../api/specs';
import type { CreateSpecRequest, UpdateSpecRequest } from '../types/spec';

// 스펙 생성 훅
export function useCreateSpec() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (data: CreateSpecRequest) => createSpec(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['specs'] });
      queryClient.invalidateQueries({ queryKey: ['dashboard'] });
    },
  });
}

// 스펙 수정 훅
export function useUpdateSpec(id: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (data: UpdateSpecRequest) => updateSpec(id, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['specs'] });
      queryClient.invalidateQueries({ queryKey: ['spec', id] });
      queryClient.invalidateQueries({ queryKey: ['dashboard'] });
    },
  });
}

// 스펙 삭제 훅
export function useDeleteSpec() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => deleteSpec(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['specs'] });
      queryClient.invalidateQueries({ queryKey: ['dashboard'] });
    },
  });
}
