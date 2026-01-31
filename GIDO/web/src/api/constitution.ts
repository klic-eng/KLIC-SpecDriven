import { fetchApi } from './client';
import type { ConstitutionResponse } from '../types/constitution';

// 헌법 준수 현황 조회
export async function fetchConstitution(): Promise<ConstitutionResponse> {
  return fetchApi<ConstitutionResponse>('/constitution');
}
