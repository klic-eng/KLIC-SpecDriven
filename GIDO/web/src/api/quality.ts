// web/src/api/quality.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { fetchApi } from './client';

export interface MetricScores {
  test: number;
  refactor: number;
  usability: number;
  security: number;
  time: number;
}

export interface QualityAnalysisResponse {
  trust_score: number;
  grade: string;
  metrics: MetricScores;
  file_count: number;
  violation_count: number;
}

export interface ViolationInfo {
  rule_id: string;
  file: string;
  line: number;
  message: string;
  severity: string;
}

export interface QualityCheckResponse {
  violations: ViolationInfo[];
  total_count: number;
}

export interface QualityCheckRequest {
  path: string;
  max_complexity?: number;
}

export const useQualityAnalysis = () => {
  return useQuery<QualityAnalysisResponse>({
    queryKey: ['quality', 'analyze'],
    queryFn: () => fetchApi<QualityAnalysisResponse>('/quality/analyze'),
  });
};

export const useQualityCheck = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (request: QualityCheckRequest) =>
      fetchApi<QualityCheckResponse>('/quality/check', {
        method: 'POST',
        body: JSON.stringify(request),
      }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['quality'] });
    },
  });
};

export interface CodeFileViolation {
  path: string;
  violation_count: number;
  critical_count: number;
  violations: ViolationInfo[];
}

export interface CodeQualityResponse {
  files: CodeFileViolation[];
  total_files: number;
  total_violations: number;
}

export const useCodeQuality = (path?: string) => {
  return useQuery<CodeQualityResponse>({
    queryKey: ['quality', 'code', path ?? ''],
    queryFn: () => {
      const endpoint = path
        ? `/quality/code?path=${encodeURIComponent(path)}`
        : '/quality/code';
      return fetchApi<CodeQualityResponse>(endpoint);
    },
    staleTime: 5 * 60 * 1000,
    gcTime: 10 * 60 * 1000,
  });
};

// Service Status API
export interface ServiceStatus {
  status: 'healthy' | 'degraded' | 'down';
  operations: string[];
  latency_ms: number;
}

export interface ServiceStatusResponse {
  services: Record<string, ServiceStatus>;
  total_operations: number;
  healthy_services: number;
  average_latency_ms: number;
  version: string;
}

export const useServiceStatus = (refetchInterval: number = 30000) => {
  return useQuery<ServiceStatusResponse>({
    queryKey: ['service-status'],
    queryFn: () => fetchApi<ServiceStatusResponse>('/service-status'),
    refetchInterval,
  });
};

// Quality Trends API
export interface QualitySnapshot {
  date: string;
  timestamp: number;
  spec_id: string;
  trust_score: number;
  t_map: number;
  r_syntax: number;
  u_std: number;
  s_sec: number;
  t_cov: number;
}

export interface TrendSummary {
  spec_id: string;
  period_days: number;
  snapshots: QualitySnapshot[];
  latest_score: number;
  earliest_score: number;
  change_percent: number;
  trend: 'improving' | 'declining' | 'stable';
}

export const useQualityTrends = (spec?: string, days: number = 30) => {
  return useQuery<TrendSummary[]>({
    queryKey: ['quality', 'trends', spec, days],
    queryFn: () => {
      const params = new URLSearchParams();
      if (spec) params.set('spec', spec);
      params.set('days', days.toString());
      return fetchApi<TrendSummary[]>(`/quality/trends?${params}`);
    },
  });
};

// Scan Status API
export interface ScanStatus {
  status: 'idle' | 'running' | 'completed' | 'failed';
  started_at: string | null;
  completed_at: string | null;
  progress: number;
  message: string;
  files_scanned: number;
  total_files: number;
}

/// 수동 스캔 시작
export async function startScan(): Promise<ScanStatus> {
  return fetchApi<ScanStatus>('/quality/scan/start', { method: 'POST' });
}

/// 스캔 상태 조회
export async function getScanStatus(): Promise<ScanStatus> {
  return fetchApi<ScanStatus>('/quality/scan/status');
}

/// 스캔 상태 훅 (폴링)
export const useScanStatus = (enabled: boolean = false) => {
  return useQuery<ScanStatus>({
    queryKey: ['quality', 'scan-status'],
    queryFn: getScanStatus,
    refetchInterval: enabled ? 1000 : false,
    enabled,
  });
};
