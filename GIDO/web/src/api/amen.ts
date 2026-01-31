import { fetchApi } from './client';
import type { AmenResponse, ExecuteAmenRequest, ExecuteAmenResponse } from '../types/amen';

// 코드 생성 이력 조회
export async function fetchAmen(): Promise<AmenResponse> {
  return fetchApi<AmenResponse>('/amen');
}

// 코드 생성 실행
export async function executeAmen(data: ExecuteAmenRequest): Promise<ExecuteAmenResponse> {
  const response = await fetch('/api/amen', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data),
  });
  if (!response.ok) {
    throw new Error(`Failed to execute amen: ${response.statusText}`);
  }
  return response.json();
}
