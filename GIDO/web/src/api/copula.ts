// Copula Knowledge Graph API Client

import { fetchApi } from './client';

// -- Types ------------------------------------------------------------------

export interface CopulaNode {
  id: string;
  label: string;
  node_type: string;
  confidence: string;
  confidence_score: number;
  tier: string | null;
  domain: string;
  community: string | null;
  summary: string;
  source: string;
}

export interface CopulaEdge {
  id: string;
  source: string;
  target: string;
  edge_type: string;
  confidence: string;
  confidence_score: number;
  evidence: string | null;
}

export interface Community {
  id: string;
  label: string;
  node_count: number;
  cohesion: number;
  node_ids: string[];
}

export interface GraphStats {
  total_nodes: number;
  total_edges: number;
  total_communities: number;
  nodes_by_type: Record<string, number>;
  edges_by_type: Record<string, number>;
}

export interface GraphResponse {
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  communities: Community[];
  health_score: number;
  stats: GraphStats;
}

export interface HealthResponse {
  score: number;
  total_nodes: number;
  total_edges: number;
  coverage: number;
}

export interface IndexResponse {
  success: boolean;
  message: string;
  stats: { nodes_added: number; edges_added: number; duration_ms: number } | null;
}

export interface GapItem {
  node_id: string;
  node_type: string;
  gap_type: string;
  severity: string;
  description: string;
  suggestion: string;
}

export interface AnalysisResponse {
  god_nodes: { node_id: string; label: string; connection_count: number; risk_score: number }[];
  surprising_connections: { source_id: string; target_id: string; surprising_score: number; reason: string }[];
  lint_issues: { severity: string; rule: string; description: string; location: string; fix_suggestion: string | null }[];
  health_score: number;
}

// -- API calls --------------------------------------------------------------

export const copulaApi = {
  graph: () => fetchApi<GraphResponse>('/copula/graph'),
  health: () => fetchApi<HealthResponse>('/copula/health'),
  search: (q: string) => fetchApi<{ results: CopulaNode[]; total: number; query: string }>(`/copula/search?q=${encodeURIComponent(q)}`),
  index: () => fetchApi<IndexResponse>('/copula/index', { method: 'POST' }),
  gaps: () => fetchApi<{ gaps: GapItem[]; total: number }>('/copula/gaps'),
  analysis: () => fetchApi<AnalysisResponse>('/copula/analysis'),
  structure: () => fetchApi<{ tree: TreeNode; depth: number; total_leaves: number }>('/copula/structure'),
};

interface TreeNode {
  id: string;
  label: string;
  children: TreeNode[];
}
