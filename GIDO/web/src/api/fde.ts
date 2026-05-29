import { fetchApi } from './client';

export interface FdeVariant {
  id: string;
  has_index: boolean;
  preview_url?: string;
}

export interface FdePrototype {
  name: string;
  variants: FdeVariant[];
  briefs: string[];
  variant_count: number;
  brief_count: number;
}

export interface FdeListResponse {
  prototypes: FdePrototype[];
  total: number;
  prototypes_dir: string;
}

export interface FdeBriefResponse {
  name: string;
  brief: string;
  content: string;
}

export interface FdeMessageResponse {
  message: string;
}

export interface FdeExportResponse {
  name: string;
  ready: boolean;
  briefs: string[];
  variants: FdeVariant[];
  files: string[];
  message: string;
}

export interface FdeDesignTokensResponse {
  name: string;
  source: string;
  tokens: Record<string, unknown>;
}

export interface FdeShareResponse {
  name: string;
  ready: boolean;
  url: string | null;
  message: string;
}

export function fetchFdePrototypes(): Promise<FdeListResponse> {
  return fetchApi<FdeListResponse>('/fde/prototypes');
}

export function fetchFdeBrief(name: string, brief: string): Promise<FdeBriefResponse> {
  return fetchApi<FdeBriefResponse>(`/fde/brief/${encodeURIComponent(name)}/${encodeURIComponent(brief)}`);
}

export function createFdePrototype(name: string, briefContent?: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>('/fde/prototypes', {
    method: 'POST',
    body: JSON.stringify({ name, brief_content: briefContent }),
  });
}

export function deleteFdePrototype(name: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/prototypes/${encodeURIComponent(name)}`, {
    method: 'DELETE',
  });
}

export function renameFdePrototype(name: string, newName: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/prototypes/${encodeURIComponent(name)}`, {
    method: 'PUT',
    body: JSON.stringify({ new_name: newName }),
  });
}

export function saveFdeBrief(name: string, brief: string, content: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/brief/${encodeURIComponent(name)}/${encodeURIComponent(brief)}`, {
    method: 'PUT',
    body: JSON.stringify({ content }),
  });
}

export function deleteFdeBrief(name: string, brief: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/brief/${encodeURIComponent(name)}/${encodeURIComponent(brief)}`, {
    method: 'DELETE',
  });
}

export function deleteFdeVariant(name: string, variant: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/variant/${encodeURIComponent(name)}/${encodeURIComponent(variant)}`, {
    method: 'DELETE',
  });
}

export function fetchFdeExport(name: string): Promise<FdeExportResponse> {
  return fetchApi<FdeExportResponse>(`/fde/prototypes/${encodeURIComponent(name)}/export`);
}

export function fetchFdeDesignTokens(name: string): Promise<FdeDesignTokensResponse> {
  return fetchApi<FdeDesignTokensResponse>(`/fde/prototypes/${encodeURIComponent(name)}/tokens`);
}

export function fetchFdeShare(name: string): Promise<FdeShareResponse> {
  return fetchApi<FdeShareResponse>(`/fde/prototypes/${encodeURIComponent(name)}/share`);
}
