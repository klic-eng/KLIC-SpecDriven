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

export const useCodeQuality = () => {
  return useQuery<CodeQualityResponse>({
    queryKey: ['quality', 'code'],
    queryFn: async () => {
      const response = await fetch('/api/quality/code');
      if (!response.ok) {
        throw new Error('Failed to fetch code quality data');
      }
      return response.json();
    },
  });
};
