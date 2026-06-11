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

export interface EngineConfigUpdate {
  model?: string;
  temperature?: number;
  max_tokens?: number;
  autonomous_mode?: boolean;
}

export interface EngineConfigMutationResponse {
  success: boolean;
  message: string;
  config: EngineConfig | null;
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

export interface EngineDashboardMetric {
  label: string;
  value: string;
  detail: string;
  tone: "primary" | "success" | "warning" | "accent" | string;
}

export interface EngineDashboardStage {
  name: string;
  status: "active" | "pending" | string;
  progress: number;
  detail: string;
}

export interface EngineDashboardAsset {
  label: string;
  value: string;
  detail: string;
}

export interface EngineLoopNode {
  id: "ratio" | "corpus" | "veritas" | string;
  label: string;
  role: string;
  total: number;
  delta: number;
  tone: "purple" | "blue" | "green" | string;
}

export interface EngineAutonomousLoop {
  current_cycle: number;
  started_at: string | null;
  elapsed_seconds: number;
  status: string;
  nodes: EngineLoopNode[];
}

export interface EngineDashboardResponse {
  id: string;
  name: string;
  description: string;
  status: string;
  uptime_seconds: number;
  last_activity: string | null;
  headline_metrics: EngineDashboardMetric[];
  stages: EngineDashboardStage[];
  assets: EngineDashboardAsset[];
  activity: EngineLogEntry[];
  recommendations: string[];
  autonomous_loop?: EngineAutonomousLoop;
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

export function updateEngineConfig(update: EngineConfigUpdate): Promise<EngineConfigMutationResponse> {
  return fetchApi<EngineConfigMutationResponse>('/engines/config', {
    method: 'PUT',
    body: JSON.stringify(update),
  });
}

export function fetchEngineLogs(level?: string, engine?: string, limit?: number): Promise<EngineLogsResponse> {
  const params = new URLSearchParams();
  if (limit) params.set('limit', String(limit));
  if (level) params.set('level', level);
  if (engine) params.set('engine', engine);
  const qs = params.toString();
  return fetchApi<EngineLogsResponse>(`/engines/logs${qs ? `?${qs}` : ''}`);
}

export function fetchEngineDashboard(engineId: string): Promise<EngineDashboardResponse> {
  return fetchApi<EngineDashboardResponse>(`/engines/${encodeURIComponent(engineId)}/dashboard`);
}
