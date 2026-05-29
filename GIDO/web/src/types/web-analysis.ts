export type WebAnalysisStepStatus = "complete" | "running" | "pending" | string;

export interface WebAnalysisStep {
  id: string;
  label: string;
  status: WebAnalysisStepStatus;
}

export interface WebAnalysisStatus {
  selected_spec: string;
  version: string;
  stage: string;
  steps: WebAnalysisStep[];
}

export interface WebAnalysisRunResult {
  ok: boolean;
  analysis_id: string;
  status: string;
}

export interface WebAnalysisScreen extends Record<string, unknown> {
  id: string;
  name: string;
  type: string;
  priority: string;
  wcag_score: number;
  status: string;
}

export interface WebAnalysisScreensResponse {
  screens: WebAnalysisScreen[];
}

export interface WcagLevelSummary {
  passed: number;
  partial: number;
  failed: number;
}

export interface WebAnalysisWcag {
  total: number;
  passed: number;
  partial: number;
  failed: number;
  levels: Record<string, WcagLevelSummary>;
}

export interface WebAnalysisIaNode {
  name: string;
  children?: WebAnalysisIaNode[];
}

export interface WebAnalysisIa {
  tree: WebAnalysisIaNode;
  depth: number;
  page_count: number;
}

export interface WebAnalysisDesignCheck extends Record<string, unknown> {
  name: string;
  score: number;
  status: string;
}

export interface WebAnalysisDesignSystem {
  consistency_score: number;
  checks: WebAnalysisDesignCheck[];
}

export interface WebAnalysisUsability {
  scores: Record<string, number>;
}

export interface WebAnalysisBreakpoint {
  width: number;
  status: string;
}

export interface WebAnalysisResponsive {
  desktop: WebAnalysisBreakpoint;
  tablet: WebAnalysisBreakpoint;
  mobile: WebAnalysisBreakpoint;
}

export interface WebAnalysisIssue extends Record<string, unknown> {
  id: string;
  severity: "critical" | "warning" | "info" | string;
  title: string;
  count: number;
}

export interface WebAnalysisIssuesResponse {
  issues: WebAnalysisIssue[];
}
