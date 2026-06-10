// Auto-Fix API 클라이언트

import { fetchApi } from './client';
import type {
  IssuesResponse,
  AnalyzeRequest,
  FixAnalysis,
  GenerateRequest,
  GenerateResponse,
  ApplyRequest,
  ApplyResponse,
  FixSession,
} from '../types/autofix';

export const autofixApi = {
  // 이슈 목록 조회
  async getIssues(params?: {
    spec_id?: string;
    severity?: string;
    auto_fixable_only?: boolean;
  }): Promise<IssuesResponse> {
    const searchParams = new URLSearchParams();
    if (params?.spec_id) searchParams.set('spec_id', params.spec_id);
    if (params?.severity) searchParams.set('severity', params.severity);
    if (params?.auto_fixable_only) searchParams.set('auto_fixable_only', 'true');

    const query = searchParams.toString();
    return fetchApi<IssuesResponse>(`/autofix/issues${query ? `?${query}` : ''}`);
  },

  // 분석 실행
  async analyze(req: AnalyzeRequest): Promise<FixAnalysis> {
    return fetchApi<FixAnalysis>('/autofix/analyze', {
      method: 'POST',
      body: JSON.stringify(req),
    });
  },

  // 수정 제안 생성
  async generate(req: GenerateRequest): Promise<GenerateResponse> {
    return fetchApi<GenerateResponse>('/autofix/generate', {
      method: 'POST',
      body: JSON.stringify(req),
    });
  },

  // 수정 적용
  async apply(req: ApplyRequest): Promise<ApplyResponse> {
    return fetchApi<ApplyResponse>('/autofix/apply', {
      method: 'POST',
      body: JSON.stringify(req),
    });
  },

  // 세션 상태 조회
  async getSession(sessionId: string): Promise<FixSession> {
    return fetchApi<FixSession>(`/autofix/sessions/${encodeURIComponent(sessionId)}`);
  },

  // 세션 목록 조회
  async getSessions(): Promise<{ sessions: FixSession[]; total: number }> {
    return fetchApi('/autofix/sessions');
  },
};
