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
  quality?: GraphQualityStats;
}

export interface GraphQualityStats {
  raw_nodes: number;
  raw_edges: number;
  visible_nodes: number;
  visible_edges: number;
  orphan_nodes_filtered: number;
  duplicate_nodes_merged: number;
  low_value_nodes_filtered: number;
  dangling_edges_filtered: number;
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

export interface AiGenerateRequest {
  prompt: string;
  anchor_node_id?: string | null;
}

export interface AiGenerateResponse {
  success: boolean;
  message: string;
  nodes: CopulaNode[];
  edges: CopulaEdge[];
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

// -- Config types ------------------------------------------------------------

export interface CopulaConfig {
  auto_index_on_start: boolean;
  sources: CopulaSource[];
}

export interface CopulaSource {
  name: string;
  path: string;
  language: string;
  enabled: boolean;
}

export interface DirEntry {
  name: string;
  path: string;
  is_dir: boolean;
  children?: DirEntry[];
}

export interface ExportResponse {
  success: boolean;
  message: string;
  format: string;
  output_dir: string;
  files: string[];
}

export interface SnapshotSummary {
  path: string;
  filename: string;
}

export interface SnapshotListResponse {
  snapshots: SnapshotSummary[];
  total: number;
}

export interface SnapshotSaveResponse {
  success: boolean;
  message: string;
  path: string;
}

export interface SnapshotDiffResponse {
  before: string;
  after: string;
  nodes_added: number;
  nodes_removed: number;
  nodes_updated: number;
  edges_added: number;
  edges_removed: number;
  health_delta: number;
}

// -- API calls --------------------------------------------------------------

export const copulaApi = {
  graph: () => fetchApi<GraphResponse>('/copula/graph'),
  health: () => fetchApi<HealthResponse>('/copula/health'),
  search: (q: string) => fetchApi<{ results: CopulaNode[]; total: number; query: string }>(`/copula/search?q=${encodeURIComponent(q)}`),
  index: () => fetchApi<IndexResponse>('/copula/index', { method: 'POST' }),
  generateWithAi: (data: AiGenerateRequest) =>
    fetchApi<AiGenerateResponse>('/copula/ai/generate', { method: 'POST', body: JSON.stringify(data) }),
  gaps: () => fetchApi<{ gaps: GapItem[]; total: number }>('/copula/gaps'),
  analysis: () => fetchApi<AnalysisResponse>('/copula/analysis'),
  structure: () => fetchApi<{ tree: TreeNode; depth: number; total_leaves: number }>('/copula/structure'),
  exportGraph: (format: 'json' | 'html' | 'obsidian') =>
    fetchApi<ExportResponse>('/copula/export', { method: 'POST', body: JSON.stringify({ format }) }),
  listSnapshots: () => fetchApi<SnapshotListResponse>('/copula/snapshots'),
  saveSnapshot: () => fetchApi<SnapshotSaveResponse>('/copula/snapshots', { method: 'POST' }),
  diffSnapshots: () => fetchApi<SnapshotDiffResponse>('/copula/snapshots/diff'),
  // Config API
  getConfig: () => fetchApi<CopulaConfig>('/copula/config'),
  updateConfig: (data: { auto_index_on_start?: boolean }) =>
    fetchApi<CopulaConfig>('/copula/config', { method: 'PUT', body: JSON.stringify(data) }),
  addSource: (data: { name: string; path: string; language: string; enabled?: boolean }) =>
    fetchApi<CopulaConfig>('/copula/config/sources', { method: 'POST', body: JSON.stringify(data) }),
  removeSource: (name: string) =>
    fetchApi<CopulaConfig>(`/copula/config/sources?name=${encodeURIComponent(name)}`, { method: 'DELETE' }),
  browseDirectory: (path?: string, depth?: number) => {
    const params = new URLSearchParams();
    if (path) params.set('path', path);
    if (depth) params.set('depth', String(depth));
    return fetchApi<DirEntry[]>(`/copula/config/browse?${params}`);
  },
};

interface TreeNode {
  id: string;
  label: string;
  children: TreeNode[];
}
