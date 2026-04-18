// web/src/api/quality.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';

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
    queryFn: async () => {
      const response = await fetch('/api/quality/analyze');
      if (!response.ok) {
        throw new Error(`Quality analysis failed: ${response.status}`);
      }
      return response.json();
    },
  });
};

export const useQualityCheck = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async (request: QualityCheckRequest) => {
      const response = await fetch('/api/quality/check', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(request),
      });

      if (!response.ok) {
        throw new Error('Quality check failed');
      }

      return response.json() as Promise<QualityCheckResponse>;
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['quality'] });
    },
  });
};

// Legacy fetchQuality function for compatibility with useQuality hook
export async function fetchQuality(): Promise<QualityAnalysisResponse> {
  const response = await fetch('/api/quality/analyze');
  if (!response.ok) {
    throw new Error(`Quality analysis failed: ${response.status}`);
  }
  return response.json();
}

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
    queryFn: async () => {
      const url = path
        ? `/api/quality/code?path=${encodeURIComponent(path)}`
        : '/api/quality/code';
      const response = await fetch(url);
      if (!response.ok) {
        throw new Error('Failed to fetch code quality data');
      }
      return response.json();
    },
    staleTime: 5 * 60 * 1000, // 5분간 캐시 사용 (백엔드와 동일)
    gcTime: 10 * 60 * 1000, // 10분 후 메모리 정리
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
    queryFn: async () => {
      const response = await fetch('/api/service-status');
      if (!response.ok) {
        throw new Error('Failed to fetch service status');
      }
      return response.json();
    },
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
    queryFn: async () => {
      const params = new URLSearchParams();
      if (spec) params.set('spec', spec);
      params.set('days', days.toString());

      const response = await fetch(`/api/quality/trends?${params}`);
      if (!response.ok) {
        throw new Error('Failed to fetch quality trends');
      }
      return response.json();
    },
  });
};

// Scan Status API
export interface ScanStatus {
  status: 'idle' | 'running' | 'completed' | 'failed';
  started_at: string | null;
  completed_at: string | null;
  progress: number; // 0.0 ~ 1.0
  message: string;
  files_scanned: number;
  total_files: number;
}

/// 수동 스캔 시작
export async function startScan(): Promise<ScanStatus> {
  const response = await fetch('/api/quality/scan/start', {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error('Failed to start scan');
  }
  return response.json();
}

/// 스캔 상태 조회
export async function getScanStatus(): Promise<ScanStatus> {
  const response = await fetch('/api/quality/scan/status');
  if (!response.ok) {
    throw new Error('Failed to get scan status');
  }
  return response.json();
}

/// 스캔 상태 훅 (폴링)
export const useScanStatus = (enabled: boolean = false) => {
  return useQuery<ScanStatus>({
    queryKey: ['quality', 'scan-status'],
    queryFn: getScanStatus,
    refetchInterval: enabled ? 1000 : false, // 실행 중일 때 1초마다 폴링
    enabled,
  });
};
