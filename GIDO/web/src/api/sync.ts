import { fetchApi } from './client';
import type { SyncResponse } from '../types/sync';

// 동기화 현황 조회
export async function fetchSync(): Promise<SyncResponse> {
  return fetchApi<SyncResponse>('/sync');
}
