import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  fetchFdePrototypes,
  fetchFdeBrief,
  createFdePrototype,
  deleteFdePrototype,
  renameFdePrototype,
  saveFdeBrief,
  deleteFdeBrief,
  deleteFdeVariant,
  fetchFdeExport,
  fetchFdeDesignTokens,
  fetchFdeShare,
} from '../api/fde';

const FDE_KEYS = {
  all: ['fde'] as const,
  prototypes: ['fde', 'prototypes'] as const,
  brief: (name: string, brief: string) => ['fde', 'brief', name, brief] as const,
  export: (name: string) => ['fde', 'export', name] as const,
  tokens: (name: string) => ['fde', 'tokens', name] as const,
  share: (name: string) => ['fde', 'share', name] as const,
};

export function useFdePrototypes() {
  return useQuery({
    queryKey: FDE_KEYS.prototypes,
    queryFn: fetchFdePrototypes,
  });
}

export function useFdeBrief(name: string, brief: string) {
  return useQuery({
    queryKey: FDE_KEYS.brief(name, brief),
    queryFn: () => fetchFdeBrief(name, brief),
    enabled: !!name && !!brief,
  });
}

export function useFdeExport(name: string | null) {
  return useQuery({
    queryKey: FDE_KEYS.export(name ?? ''),
    queryFn: () => fetchFdeExport(name ?? ''),
    enabled: !!name,
  });
}

export function useFdeDesignTokens(name: string | null) {
  return useQuery({
    queryKey: FDE_KEYS.tokens(name ?? ''),
    queryFn: () => fetchFdeDesignTokens(name ?? ''),
    enabled: !!name,
  });
}

export function useFdeShare(name: string | null) {
  return useQuery({
    queryKey: FDE_KEYS.share(name ?? ''),
    queryFn: () => fetchFdeShare(name ?? ''),
    enabled: !!name,
  });
}

export function useCreatePrototype() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ name, briefContent }: { name: string; briefContent?: string }) =>
      createFdePrototype(name, briefContent),
    onSuccess: () => qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes }),
  });
}

export function useDeletePrototype() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => deleteFdePrototype(name),
    onSuccess: () => qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes }),
  });
}

export function useRenamePrototype() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ name, newName }: { name: string; newName: string }) =>
      renameFdePrototype(name, newName),
    onSuccess: () => qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes }),
  });
}

export function useSaveBrief() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ name, brief, content }: { name: string; brief: string; content: string }) =>
      saveFdeBrief(name, brief, content),
    onSuccess: (_data, vars) => {
      qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes });
      qc.invalidateQueries({ queryKey: FDE_KEYS.brief(vars.name, vars.brief) });
    },
  });
}

export function useDeleteBrief() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ name, brief }: { name: string; brief: string }) =>
      deleteFdeBrief(name, brief),
    onSuccess: () => qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes }),
  });
}

export function useDeleteVariant() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ name, variant }: { name: string; variant: string }) =>
      deleteFdeVariant(name, variant),
    onSuccess: () => qc.invalidateQueries({ queryKey: FDE_KEYS.prototypes }),
  });
}
