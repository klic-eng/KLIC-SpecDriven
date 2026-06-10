import { fetchApi } from './client';
import type { SteeringResponse, SteeringMutationResponse } from '../types/steering';

export async function fetchSteering(specId: string): Promise<SteeringResponse> {
  return fetchApi<SteeringResponse>(`/specs/${encodeURIComponent(specId)}/steering`);
}

export async function updateSteering(specId: string, content: string): Promise<SteeringMutationResponse> {
  return fetchApi<SteeringMutationResponse>(`/specs/${encodeURIComponent(specId)}/steering`, {
    method: 'PUT',
    body: JSON.stringify({ content }),
  });
}

export async function generatePreSteering(specId: string): Promise<SteeringMutationResponse> {
  return fetchApi<SteeringMutationResponse>(`/specs/${encodeURIComponent(specId)}/pre-steering`, {
    method: 'POST',
  });
}
