import { fetchApi } from './client';

export interface FdeVariant {
  id: string;
  has_index: boolean;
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

export function fetchFdePrototypes(): Promise<FdeListResponse> {
  return fetchApi<FdeListResponse>('/fde/prototypes');
}

export function fetchFdeBrief(name: string, brief: string): Promise<FdeBriefResponse> {
  return fetchApi<FdeBriefResponse>(`/fde/brief/${name}/${brief}`);
}

export function createFdePrototype(name: string, briefContent?: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>('/fde/prototypes', {
    method: 'POST',
    body: JSON.stringify({ name, brief_content: briefContent }),
  });
}

export function deleteFdePrototype(name: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/prototypes/${name}`, {
    method: 'DELETE',
  });
}

export function renameFdePrototype(name: string, newName: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/prototypes/${name}`, {
    method: 'PUT',
    body: JSON.stringify({ new_name: newName }),
  });
}

export function saveFdeBrief(name: string, brief: string, content: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/brief/${name}/${brief}`, {
    method: 'PUT',
    body: JSON.stringify({ content }),
  });
}

export function deleteFdeBrief(name: string, brief: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/brief/${name}/${brief}`, {
    method: 'DELETE',
  });
}

export function deleteFdeVariant(name: string, variant: string): Promise<FdeMessageResponse> {
  return fetchApi<FdeMessageResponse>(`/fde/variant/${name}/${variant}`, {
    method: 'DELETE',
  });
}
