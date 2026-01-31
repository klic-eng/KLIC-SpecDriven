// Export 관련 타입

export interface ExportResponse {
  spec_id: string;
  format: string;
  content: string;
  filename: string;
}

export type ExportFormat = 'html' | 'json' | 'csv' | 'markdown' | 'pdf';
