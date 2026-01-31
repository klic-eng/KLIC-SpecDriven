import { fetchApi } from './client';
import type { GapAnalysisResponse } from '../types/gap';

export async function fetchGapAnalysis(): Promise<GapAnalysisResponse> {
  return fetchApi<GapAnalysisResponse>('/gap');
}
