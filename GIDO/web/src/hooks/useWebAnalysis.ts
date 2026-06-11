import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  fetchWebAnalysisDesignSystem,
  fetchWebAnalysisIa,
  fetchWebAnalysisIssues,
  fetchWebAnalysisResponsive,
  fetchWebAnalysisScreens,
  fetchWebAnalysisStatus,
  fetchWebAnalysisUsability,
  fetchWebAnalysisWcag,
  startWebAnalysis,
} from "@/api/web-analysis";
import type {
  WebAnalysisDesignSystem,
  WebAnalysisIa,
  WebAnalysisIssuesResponse,
  WebAnalysisResponsive,
  WebAnalysisScreensResponse,
  WebAnalysisStatus,
  WebAnalysisUsability,
  WebAnalysisWcag,
} from "@/types/web-analysis";

export const WEB_ANALYSIS_KEYS = {
  all: ["web-analysis"] as const,
  status: ["web-analysis", "status"] as const,
  screens: ["web-analysis", "screens"] as const,
  wcag: ["web-analysis", "wcag"] as const,
  ia: ["web-analysis", "ia"] as const,
  designSystem: ["web-analysis", "design-system"] as const,
  usability: ["web-analysis", "usability"] as const,
  responsive: ["web-analysis", "responsive"] as const,
  issues: ["web-analysis", "issues"] as const,
};

const EMPTY_STATUS: WebAnalysisStatus = {
  selected_spec: "",
  version: "",
  stage: "",
  steps: [],
};

const EMPTY_SCREENS: WebAnalysisScreensResponse = {
  screens: [],
};

const EMPTY_WCAG: WebAnalysisWcag = {
  total: 0,
  passed: 0,
  partial: 0,
  failed: 0,
  levels: {},
};

const EMPTY_IA: WebAnalysisIa = {
  tree: { name: "-", children: [] },
  depth: 0,
  page_count: 0,
};

const EMPTY_DESIGN_SYSTEM: WebAnalysisDesignSystem = {
  consistency_score: 0,
  checks: [],
};

const EMPTY_USABILITY: WebAnalysisUsability = {
  scores: {},
};

const EMPTY_RESPONSIVE: WebAnalysisResponsive = {
  desktop: { width: 0, status: "unknown" },
  tablet: { width: 0, status: "unknown" },
  mobile: { width: 0, status: "unknown" },
};

const EMPTY_ISSUES: WebAnalysisIssuesResponse = {
  issues: [],
};

function withFallback<T>(query: ReturnType<typeof useQuery<T>>, fallback: T) {
  return {
    ...query,
    data: query.data ?? fallback,
    isLoading: query.data ? query.isLoading : false,
    isFallback: !query.data,
  };
}

export function useWebAnalysisStatus() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.status, queryFn: fetchWebAnalysisStatus });
  return withFallback(query, EMPTY_STATUS);
}

export function useStartWebAnalysis() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: startWebAnalysis,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: WEB_ANALYSIS_KEYS.all }),
  });
}

export function useWebAnalysisScreens() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.screens, queryFn: fetchWebAnalysisScreens });
  return withFallback(query, EMPTY_SCREENS);
}

export function useWebAnalysisWcag() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.wcag, queryFn: fetchWebAnalysisWcag });
  return withFallback(query, EMPTY_WCAG);
}

export function useWebAnalysisIa() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.ia, queryFn: fetchWebAnalysisIa });
  return withFallback(query, EMPTY_IA);
}

export function useWebAnalysisDesignSystem() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.designSystem, queryFn: fetchWebAnalysisDesignSystem });
  return withFallback(query, EMPTY_DESIGN_SYSTEM);
}

export function useWebAnalysisUsability() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.usability, queryFn: fetchWebAnalysisUsability });
  return withFallback(query, EMPTY_USABILITY);
}

export function useWebAnalysisResponsive() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.responsive, queryFn: fetchWebAnalysisResponsive });
  return withFallback(query, EMPTY_RESPONSIVE);
}

export function useWebAnalysisIssues() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.issues, queryFn: fetchWebAnalysisIssues });
  return withFallback(query, EMPTY_ISSUES);
}
