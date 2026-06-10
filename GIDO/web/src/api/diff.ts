import { fetchApi } from './client';
import type { DiffResponse } from '../types/diff';

export async function fetchDiff(specId: string): Promise<DiffResponse> {
  return fetchApi<DiffResponse>(`/diff/${encodeURIComponent(specId)}`);
}
