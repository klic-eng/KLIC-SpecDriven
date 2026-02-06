// HADA API - 인지적 사고 검토

import { fetchApi } from './client';

// HADA 에이전트 타입
export type AgentType = 'inverter' | 'reducer' | 'moonshoter' | 'governor' | 'paradox';

// 검토 대상 타입
export type ReviewTargetType = 'spec' | 'code';

// 심각도 수준
export type Severity = 'critical' | 'high' | 'medium' | 'low';

// 단계 결과
export interface PhaseResult {
  phase: number;
  agents: string[];
  options: ReviewOption[];
}

// 검토 옵션
export interface ReviewOption {
  id: string;
  title: string;
  description: string;
  pros: string[];
  cons: string[];
  from_agent: string;
}

// 가드레일 결과
export interface GuardrailResult {
  passed: boolean;
  score: number;
  blockers: string[];
  recommendations: string[];
  principle_scores: PrincipleScore[];
}

// 원칙 점수
export interface PrincipleScore {
  principle: string;
  score: number;
  status: 'pass' | 'warn' | 'fail';
}

// HADA 리뷰 결과
export interface HadaReview {
  id: string;
  target: {
    type: ReviewTargetType;
    spec_name?: string;
    code_paths?: string[];
  };
  phases: PhaseResult[];
  final_selection: Selection | null;
  guardrail: GuardrailResult | null;
  timestamp: string;
  retry_count: number;
}

// 최종 선택
export interface Selection {
  option_id: string;
  reason: string;
}

// 리뷰 생성 요청
export interface CreateReviewRequest {
  target_type: ReviewTargetType;
  spec_name?: string;
  code_paths?: string[];
  task?: string;
}

// 리뷰 목록 응답
export interface ReviewListResponse {
  reviews: HadaReview[];
  total: number;
}

// 단일 에이전트 실행 요청
export interface AgentRequest {
  agent: AgentType;
  task: string;
  context?: string;
}

// 단일 에이전트 응답
export interface AgentResponse {
  agent: AgentType;
  emoji: string;
  result: {
    content: string;
    options?: ReviewOption[];
    risks?: string[];
  };
}

/**
 * HADA 리뷰 목록 조회
 */
export async function listReviews(): Promise<ReviewListResponse> {
  return fetchApi<ReviewListResponse>('/hada/reviews');
}

/**
 * 특정 HADA 리뷰 조회
 */
export async function getReview(id: string): Promise<HadaReview> {
  return fetchApi<HadaReview>(`/hada/reviews/${id}`);
}

/**
 * 새 HADA 리뷰 생성 (Interactive 모드)
 */
export async function createReview(request: CreateReviewRequest): Promise<HadaReview> {
  return fetchApi<HadaReview>('/hada/reviews', {
    method: 'POST',
    body: JSON.stringify(request),
  });
}

/**
 * 단일 에이전트 실행
 */
export async function executeAgent(request: AgentRequest): Promise<AgentResponse> {
  return fetchApi<AgentResponse>('/hada/agent', {
    method: 'POST',
    body: JSON.stringify(request),
  });
}

/**
 * 스펙에 대한 HADA 리뷰 생성
 */
export async function reviewSpec(specName: string, task?: string): Promise<HadaReview> {
  return createReview({
    target_type: 'spec',
    spec_name: specName,
    task,
  });
}

/**
 * 코드에 대한 HADA 리뷰 생성
 */
export async function reviewCode(codePaths: string[], task?: string): Promise<HadaReview> {
  return createReview({
    target_type: 'code',
    code_paths: codePaths,
    task,
  });
}

/**
 * 리뷰 삭제
 */
export async function deleteReview(id: string): Promise<void> {
  return fetchApi<void>(`/hada/reviews/${id}`, {
    method: 'DELETE',
  });
}
