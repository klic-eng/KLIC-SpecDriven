import { fetchApi } from './client';
import type { ExportResponse, ExportFormat } from '../types/export';

export async function fetchExport(specId: string, format: ExportFormat): Promise<ExportResponse> {
  return fetchApi<ExportResponse>(`/export/${specId}?format=${format}`);
}

export function downloadExport(response: ExportResponse) {
  const blob = new Blob([response.content], { type: getContentType(response.format) });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = response.filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

function getContentType(format: string): string {
  switch (format) {
    case 'html':
      return 'text/html';
    case 'json':
      return 'application/json';
    case 'csv':
      return 'text/csv';
    case 'markdown':
      return 'text/markdown';
    default:
      return 'text/plain';
  }
}
