import { fetchApi } from './client';

export interface EngineStatusEntry {
  name: string;
  status: string;
  uptime_seconds: number;
  last_activity: string | null;
}

export interface EnginesStatusResponse {
  engines: EngineStatusEntry[];
}

export interface EngineMetricsResponse {
  tokens: number;
  tasks: number;
  inferences: number;
  latency_ms: number;
}

export interface EngineConfig {
  model: string;
  temperature: number;
  max_tokens: number;
  autonomous_mode: boolean;
}

export interface EngineLogEntry {
  timestamp: string;
  level: string;
  message: string;
}

export interface EngineLogsResponse {
  entries: EngineLogEntry[];
  total: number;
}

export function fetchEnginesStatus(): Promise<EnginesStatusResponse> {
  return fetchApi<EnginesStatusResponse>('/engines/status');
}

export function fetchEngineMetrics(): Promise<EngineMetricsResponse> {
  return fetchApi<EngineMetricsResponse>('/engines/metrics');
}

export function fetchEngineConfig(): Promise<EngineConfig> {
  return fetchApi<EngineConfig>('/engines/config');
}

export function fetchEngineLogs(level?: string, limit?: number): Promise<EngineLogsResponse> {
  const params = new URLSearchParams();
  if (level) params.set('level', level);
  if (limit) params.set('limit', String(limit));
  const qs = params.toString();
  return fetchApi<EngineLogsResponse>(`/engines/logs${qs ? `?${qs}` : ''}`);
}
