// 동기화 상태
export interface SyncStatus {
  rate: number;
  implemented: number;
  missing: number;
  orphans: number;
}

// 동기화 항목
export interface SyncItem {
  requirement_id: string;
  spec_id: string;
  status: 'implemented' | 'missing';
  locations?: string[];
}

// Orphan 코드
export interface OrphanCode {
  id: string;
  file: string;
  line: number;
  content: string;
}

// 동기화 응답
export interface SyncResponse {
  status: SyncStatus;
  implemented: SyncItem[];
  missing: SyncItem[];
  orphans: OrphanCode[];
}
