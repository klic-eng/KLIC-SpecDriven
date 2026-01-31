// Auto-Fix React Hooks

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { autofixApi } from '../api/autofix';
import type {
  FixIssue,
  FixSession,
  GenerateRequest,
  ApplyRequest,
  IssuesQuery,
} from '../types/autofix';

// 이슈 목록 조회
export function useIssues(params?: IssuesQuery) {
  return useQuery<FixIssue[]>({
    queryKey: ['autofix', 'issues', params],
    queryFn: async () => {
      const response = await autofixApi.getIssues(params);
      return response.issues;
    },
  });
}

// 분석 실행
export function useAnalyze() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (specId: string) =>
      autofixApi.analyze({ spec_id: specId }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['autofix'] });
    },
  });
}

// 수정 제안 생성
export function useGenerateFixes() {
  return useMutation({
    mutationFn: (req: GenerateRequest) => autofixApi.generate(req),
  });
}

// 수정 적용
export function useApplyFixes() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (req: ApplyRequest) => autofixApi.apply(req),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['autofix'] });
    },
  });
}

// 세션 조회
export function useFixSession(sessionId: string | null) {
  return useQuery<FixSession>({
    queryKey: ['autofix', 'session', sessionId],
    queryFn: async () => {
      if (!sessionId) throw new Error('Session ID required');
      return autofixApi.getSession(sessionId);
    },
    enabled: !!sessionId,
    // refetchInterval: (query) => {
    //   // 진행 중인 세션은 2초마다 폴링
    //   const data = query.state.data;
    //   if (data && (data.status === 'analyzing' || data.status === 'applying')) {
    //     return 2000;
    //   }
    //   return false;
    // },
  });
}

// 세션 목록 조회
export function useFixSessions() {
  return useQuery<{ sessions: FixSession[]; total: number }>({
    queryKey: ['autofix', 'sessions'],
    queryFn: () => autofixApi.getSessions(),
  });
}
