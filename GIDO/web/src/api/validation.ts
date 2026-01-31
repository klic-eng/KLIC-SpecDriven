import { fetchApi } from './client';
import type { ValidationResponse } from '../types/validation';

export async function fetchValidation(): Promise<ValidationResponse> {
  return fetchApi<ValidationResponse>('/validate');
}
