import { fetchApi } from "@/api/client";
import type {
  WebAnalysisDesignSystem,
  WebAnalysisIa,
  WebAnalysisIssuesResponse,
  WebAnalysisResponsive,
  WebAnalysisRunResult,
  WebAnalysisScreensResponse,
  WebAnalysisStatus,
  WebAnalysisUsability,
  WebAnalysisWcag,
} from "@/types/web-analysis";

export function fetchWebAnalysisStatus() {
  return fetchApi<WebAnalysisStatus>("/web-analysis/status");
}

export function startWebAnalysis(specId: string) {
  return fetchApi<WebAnalysisRunResult>("/web-analysis/run", {
    method: "POST",
    body: JSON.stringify({ spec_id: specId }),
  });
}

export function fetchWebAnalysisScreens() {
  return fetchApi<WebAnalysisScreensResponse>("/web-analysis/screens");
}

export function fetchWebAnalysisWcag() {
  return fetchApi<WebAnalysisWcag>("/web-analysis/wcag");
}

export function fetchWebAnalysisIa() {
  return fetchApi<WebAnalysisIa>("/web-analysis/ia");
}

export function fetchWebAnalysisDesignSystem() {
  return fetchApi<WebAnalysisDesignSystem>("/web-analysis/design-system");
}

export function fetchWebAnalysisUsability() {
  return fetchApi<WebAnalysisUsability>("/web-analysis/usability");
}

export function fetchWebAnalysisResponsive() {
  return fetchApi<WebAnalysisResponsive>("/web-analysis/responsive");
}

export function fetchWebAnalysisIssues() {
  return fetchApi<WebAnalysisIssuesResponse>("/web-analysis/issues");
}
