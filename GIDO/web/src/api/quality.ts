import { fetchApi } from './client';
import type { QualityResponse } from '../types/quality';

export async function fetchQuality(): Promise<QualityResponse> {
  return fetchApi<QualityResponse>('/quality');
}
