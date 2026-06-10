import { fetchApi } from './client';
import type { ImpactResponse } from '../types/impact';

export async function fetchImpact(specId: string): Promise<ImpactResponse> {
  return fetchApi<ImpactResponse>(`/impact/${encodeURIComponent(specId)}`);
}
