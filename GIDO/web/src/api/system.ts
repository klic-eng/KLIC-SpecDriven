import { fetchApi } from './client';

export interface SystemResourcesResponse {
  cpu_percent: number;
  memory_percent: number;
  memory_used_mb: number;
  memory_total_mb: number;
  network_mbps: number;
  uptime_seconds: number;
  response_time_ms: number;
}

export function fetchSystemResources(): Promise<SystemResourcesResponse> {
  return fetchApi<SystemResourcesResponse>('/system/resources');
}
