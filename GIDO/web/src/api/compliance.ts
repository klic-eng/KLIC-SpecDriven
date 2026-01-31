import { fetchApi } from './client';
import type { ComplianceResponse } from '../types/compliance';

export async function fetchCompliance(): Promise<ComplianceResponse> {
  return fetchApi<ComplianceResponse>('/compliance');
}
