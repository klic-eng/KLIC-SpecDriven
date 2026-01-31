import { fetchApi } from './client';
import type { SearchResponse } from '../types/search';

export async function fetchSearch(query: string): Promise<SearchResponse> {
  return fetchApi<SearchResponse>(`/search?q=${encodeURIComponent(query)}`);
}
