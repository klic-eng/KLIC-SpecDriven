import { fetchApi } from './client';
import type { PhaseProgressResponse } from '../types/phases';

export async function fetchPhases(): Promise<PhaseProgressResponse> {
  return fetchApi<PhaseProgressResponse>('/phases');
}
