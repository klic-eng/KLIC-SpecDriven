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

const FALLBACK_STATUS: WebAnalysisStatus = {
  selected_spec: "G-SPEC-AUTH-001",
  version: "v2.1.0",
  stage: "screen-analysis",
  steps: [
    { id: "select", label: "스펙 선택", status: "complete" },
    { id: "ia", label: "정보 구조 분석", status: "complete" },
    { id: "screens", label: "화면 구조 분석", status: "running" },
    { id: "wcag", label: "WCAG 2.2", status: "pending" },
  ],
};

const FALLBACK_SCREENS: WebAnalysisScreensResponse = {
  screens: [
    { id: "SCR-001", name: "대시보드", type: "Page", priority: "high", wcag_score: 92, status: "pass" },
    { id: "SCR-002", name: "스펙 관리", type: "Page", priority: "high", wcag_score: 88, status: "pass" },
    { id: "SCR-003", name: "품질 분석", type: "Panel", priority: "medium", wcag_score: 81, status: "warning" },
  ],
};

const FALLBACK_WCAG: WebAnalysisWcag = {
  total: 12,
  passed: 9,
  partial: 2,
  failed: 1,
  levels: {
    A: { passed: 4, partial: 0, failed: 0 },
    AA: { passed: 5, partial: 2, failed: 1 },
  },
};

const FALLBACK_IA: WebAnalysisIa = {
  tree: { name: "Root", children: [{ name: "Dashboard" }, { name: "Specs" }, { name: "Quality" }] },
  depth: 2,
  page_count: 3,
};

const FALLBACK_DESIGN_SYSTEM: WebAnalysisDesignSystem = {
  consistency_score: 86,
  checks: [
    { name: "색상 토큰", score: 90, status: "pass" },
    { name: "간격 규칙", score: 84, status: "warning" },
  ],
};

const FALLBACK_USABILITY: WebAnalysisUsability = {
  scores: { visibility: 82, consistency: 88, feedback: 76 },
};

const FALLBACK_RESPONSIVE: WebAnalysisResponsive = {
  desktop: { width: 1440, status: "pass" },
  tablet: { width: 768, status: "pass" },
  mobile: { width: 390, status: "warning" },
};

const FALLBACK_ISSUES: WebAnalysisIssuesResponse = {
  issues: [
    { id: "A11Y-1", severity: "warning", title: "일부 버튼 레이블 확인 필요", count: 2 },
  ],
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
  return withFallback(query, FALLBACK_STATUS);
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
  return withFallback(query, FALLBACK_SCREENS);
}

export function useWebAnalysisWcag() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.wcag, queryFn: fetchWebAnalysisWcag });
  return withFallback(query, FALLBACK_WCAG);
}

export function useWebAnalysisIa() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.ia, queryFn: fetchWebAnalysisIa });
  return withFallback(query, FALLBACK_IA);
}

export function useWebAnalysisDesignSystem() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.designSystem, queryFn: fetchWebAnalysisDesignSystem });
  return withFallback(query, FALLBACK_DESIGN_SYSTEM);
}

export function useWebAnalysisUsability() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.usability, queryFn: fetchWebAnalysisUsability });
  return withFallback(query, FALLBACK_USABILITY);
}

export function useWebAnalysisResponsive() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.responsive, queryFn: fetchWebAnalysisResponsive });
  return withFallback(query, FALLBACK_RESPONSIVE);
}

export function useWebAnalysisIssues() {
  const query = useQuery({ queryKey: WEB_ANALYSIS_KEYS.issues, queryFn: fetchWebAnalysisIssues });
  return withFallback(query, FALLBACK_ISSUES);
}
