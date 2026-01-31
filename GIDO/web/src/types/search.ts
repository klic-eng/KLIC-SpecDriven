// 검색 관련 타입

export interface SearchResponse {
  query: string;
  total: number;
  results: SearchResult[];
}

export interface SearchResult {
  spec_id: string;
  spec_title: string;
  requirement_id?: string;
  content: string;
  line: number;
  highlight: string;
}
