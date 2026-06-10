import { fetchApi } from './client';
import type {
  SpecListResponse,
  SpecDetail,
  SpecFilters,
  CreateSpecRequest,
  UpdateSpecRequest,
  SpecMutationResponse
} from '../types/spec';

// 스펙 목록 조회
export async function fetchSpecs(filters?: SpecFilters): Promise<SpecListResponse> {
  const params = new URLSearchParams();
  if (filters?.tier) params.set('tier', filters.tier);
  if (filters?.status) params.set('status', filters.status);
  if (filters?.search) params.set('search', filters.search);

  const query = params.toString();
  return fetchApi<SpecListResponse>(`/specs${query ? `?${query}` : ''}`);
}

// 스펙 상세 조회
export async function fetchSpec(id: string): Promise<SpecDetail> {
  return fetchApi<SpecDetail>(`/specs/${encodeURIComponent(id)}`);
}

// 스펙 생성
export async function createSpec(data: CreateSpecRequest): Promise<SpecMutationResponse> {
  return fetchApi<SpecMutationResponse>('/specs', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

// 스펙 수정
export async function updateSpec(id: string, data: UpdateSpecRequest): Promise<SpecMutationResponse> {
  return fetchApi<SpecMutationResponse>(`/specs/${encodeURIComponent(id)}`, {
    method: 'PUT',
    body: JSON.stringify(data),
  });
}

// 스펙 삭제
export async function deleteSpec(id: string): Promise<SpecMutationResponse> {
  return fetchApi<SpecMutationResponse>(`/specs/${encodeURIComponent(id)}`, {
    method: 'DELETE',
  });
}
