// MUSE API Client
// Memory-Understanding-Skill-Evolution System REST API

import { fetchApi } from './client';

// ==================== Types ====================

export interface MuseStatus {
  total_observations: number;
  total_patterns: number;
  total_instincts: number;
  total_suggestions: number;
  acceptance_rate: number;
  active_domains: string[];
  last_analysis: string;
}

export interface Pattern {
  id: string;
  pattern: string;
  confidence: number;
  count: number;
  domain: string;
  created_at: string;
}

export interface Instinct {
  id: string;
  trigger: string;
  confidence: number;
  domain: string;
  action: string;
  evidence: string;
  created_at: string;
  source: 'manual' | 'auto_discovered';
}

export interface Suggestion {
  id: string;
  type: 'skill' | 'rule' | 'hook';
  title: string;
  description: string;
  confidence: number;
  created_at: string;
}

export interface Rule {
  id: string;
  rule: string;
  event: string;
  matcher: string;
  action: string;
  enabled: boolean;
}

export interface ErrorEntry {
  id: string;
  pattern: string;
  count: number;
  resolution: string;
  hook_generated: boolean;
}

export interface MemorySummary {
  total_sessions: number;
  recent_sessions: SessionSummary[];
  memory_size: number;
}

export interface SessionSummary {
  date: string;
  tasks: string[];
  problems_solved: string[];
  learnings: string[];
}

export interface ContextSearchResult {
  items: ContextItem[];
  total_found: number;
  search_time_ms: number;
  layers_queried: string[];
}

export interface ContextItem {
  id: string;
  layer: string;
  content: string;
  source: string;
  confidence: number;
  tags: string[];
  metadata: {
    itemType: 'Knowledge' | 'Learning' | 'Observation';
    validated: boolean;
    domain?: string;
  };
}

export interface ImportResult {
  imported: number;
}

export interface DomainInfo {
  name: string;
  count: number;
}

// ==================== Filter Types ====================

export interface PatternFilters {
  domain?: string;
  min_confidence?: number;
  limit?: number;
}

export interface InstinctFilters {
  domain?: string;
  min_confidence?: number;
}

export interface SuggestionFilters {
  limit?: number;
}

export interface ExportOptions {
  domains?: string[];
  format?: 'json' | 'tar.gz';
}

export interface ContextSearchOptions {
  layers?: string[];
  limit?: number;
}

// ==================== Status & Dashboard ====================

export async function getMuseStatus(): Promise<MuseStatus> {
  return fetchApi<MuseStatus>('/muse/status');
}

// ==================== Patterns ====================

export async function getPatterns(filters?: PatternFilters): Promise<Pattern[]> {
  const params = new URLSearchParams();
  if (filters?.domain) params.set('domain', filters.domain);
  if (filters?.min_confidence) params.set('min_confidence', filters.min_confidence.toString());
  if (filters?.limit) params.set('limit', filters.limit.toString());

  const query = params.toString();
  return fetchApi<Pattern[]>(`/muse/patterns${query ? `?${query}` : ''}`);
}

export async function getPattern(id: string): Promise<Pattern> {
  return fetchApi<Pattern>(`/muse/patterns/${id}`);
}

// ==================== Instincts ====================

export async function getInstincts(filters?: InstinctFilters): Promise<Instinct[]> {
  const params = new URLSearchParams();
  if (filters?.domain) params.set('domain', filters.domain);
  if (filters?.min_confidence) params.set('min_confidence', filters.min_confidence.toString());

  const query = params.toString();
  return fetchApi<Instinct[]>(`/muse/instincts${query ? `?${query}` : ''}`);
}

export async function getInstinct(id: string): Promise<Instinct> {
  return fetchApi<Instinct>(`/muse/instincts/${id}`);
}

export async function exportInstincts(options?: ExportOptions): Promise<Blob> {
  const params = new URLSearchParams();
  if (options?.domains) params.set('domains', options.domains.join(','));
  if (options?.format) params.set('format', options.format);

  const response = await fetch(`/api/muse/instincts/export${params.toString() ? `?${params}` : ''}`);
  if (!response.ok) throw new Error('Export failed');
  return response.blob();
}

export async function importInstincts(instincts: unknown[]): Promise<ImportResult> {
  const response = await fetch('/api/muse/instincts/import', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(instincts),
  });

  if (!response.ok) throw new Error('Import failed');
  return response.json();
}

// ==================== Suggestions ====================

export async function getSuggestions(limit?: number): Promise<Suggestion[]> {
  return fetchApi<Suggestion[]>(`/muse/suggestions${limit !== undefined ? `?limit=${limit}` : ''}`);
}

export async function acceptSuggestion(id: string): Promise<void> {
  const response = await fetch(`/api/muse/suggestions/${id}/accept`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to accept suggestion');
}

export async function rejectSuggestion(id: string): Promise<void> {
  const response = await fetch(`/api/muse/suggestions/${id}/reject`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to reject suggestion');
}

// ==================== Rules ====================

export async function getRules(): Promise<Rule[]> {
  return fetchApi<Rule[]>('/muse/rules');
}

export async function addRule(rule: string): Promise<Rule> {
  const response = await fetch('/api/muse/rules', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ rule }),
  });

  if (!response.ok) throw new Error('Failed to add rule');
  return response.json();
}

export async function removeRule(id: string): Promise<void> {
  const response = await fetch(`/api/muse/rules/${id}`, {
    method: 'DELETE',
  });

  if (!response.ok) throw new Error('Failed to remove rule');
}

export async function enableRule(id: string): Promise<void> {
  const response = await fetch(`/api/muse/rules/${id}/enable`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to enable rule');
}

export async function disableRule(id: string): Promise<void> {
  const response = await fetch(`/api/muse/rules/${id}/disable`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to disable rule');
}

// ==================== Errors ====================

export async function getErrors(): Promise<ErrorEntry[]> {
  return fetchApi<ErrorEntry[]>('/muse/errors');
}

export async function getError(id: string): Promise<ErrorEntry> {
  return fetchApi<ErrorEntry>(`/muse/errors/${id}`);
}

export async function generateErrorHook(id: string): Promise<Rule> {
  const response = await fetch(`/api/muse/errors/${id}/generate-hook`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to generate hook');
  return response.json();
}

// ==================== Memory ====================

export async function getMemorySummary(): Promise<MemorySummary> {
  return fetchApi<MemorySummary>('/muse/memory');
}

export async function getMemoryContent(type: 'soul' | 'memory' | 'heartbeat'): Promise<string> {
  const response = await fetch(`/api/muse/markdown/${type}`);
  if (!response.ok) throw new Error('Failed to fetch memory content');
  return response.text();
}

export async function updateMemoryContent(type: 'soul' | 'memory', content: string): Promise<void> {
  const response = await fetch(`/api/muse/markdown/${type}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ content }),
  });

  if (!response.ok) throw new Error('Failed to update memory content');
}

export async function searchMemory(query: string): Promise<ContextSearchResult> {
  return fetchApi<ContextSearchResult>(`/muse/memory/search?query=${encodeURIComponent(query)}`);
}

// ==================== Context Search ====================

export async function searchContext(query: string, options?: ContextSearchOptions): Promise<ContextSearchResult> {
  const params = new URLSearchParams();
  params.set('query', query);
  if (options?.layers) params.set('layers', options.layers.join(','));
  if (options?.limit) params.set('limit', options.limit.toString());

  return fetchApi<ContextSearchResult>(`/muse/context/search?${params}`);
}

// ==================== Evolution ====================

export async function getDomains(): Promise<DomainInfo[]> {
  return fetchApi<DomainInfo[]>('/muse/domains');
}

export async function evolveDomain(domain: string): Promise<Suggestion> {
  const response = await fetch(`/api/muse/evolve/${encodeURIComponent(domain)}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
  });

  if (!response.ok) throw new Error('Failed to evolve domain');
  return response.json();
}

// ==================== React Query Keys ====================

export const museKeys = {
  status: ['muse', 'status'] as const,
  patterns: (filters?: PatternFilters) =>
    ['muse', 'patterns', filters] as const,
  pattern: (id: string) => ['muse', 'patterns', id] as const,
  instincts: (filters?: InstinctFilters) =>
    ['muse', 'instincts', filters] as const,
  instinct: (id: string) => ['muse', 'instincts', id] as const,
  suggestions: (limit?: number) => ['muse', 'suggestions', limit] as const,
  suggestion: (id: string) => ['muse', 'suggestions', id] as const,
  rules: ['muse', 'rules'] as const,
  rule: (id: string) => ['muse', 'rules', id] as const,
  errors: ['muse', 'errors'] as const,
  error: (id: string) => ['muse', 'errors', id] as const,
  memory: ['muse', 'memory'] as const,
  markdown: (type: 'soul' | 'memory' | 'heartbeat') => ['muse', 'markdown', type] as const,
  domains: ['muse', 'domains'] as const,
  context: (query: string, options?: ContextSearchOptions) =>
    ['muse', 'context', query, options] as const,
} as const;
