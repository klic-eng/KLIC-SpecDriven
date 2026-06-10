import { QueryClient } from '@tanstack/react-query';

// API 기본 URL
const API_BASE = '/api';

// Query Client 설정
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 1000 * 60, // 1분
      refetchOnWindowFocus: true,
      retry: 1,
    },
  },
});

async function apiFetch(endpoint: string, options?: RequestInit): Promise<Response> {
  const response = await fetch(`${API_BASE}${endpoint}`, {
    headers: {
      'Content-Type': 'application/json',
      ...options?.headers,
    },
    ...options,
  });

  if (!response.ok) {
    let message = `API Error: ${response.status} ${response.statusText}`;
    try {
      const body = await response.json();
      if (body.error || body.message) {
        message = body.error || body.message;
      }
    } catch {
      // JSON 아닌 경우 기본 메시지 사용
    }
    throw new Error(message);
  }

  return response;
}

export async function fetchApi<T>(endpoint: string, options?: RequestInit): Promise<T> {
  const response = await apiFetch(endpoint, options);
  if (response.status === 204 || response.status === 205) {
    return undefined as T;
  }
  return response.json();
}

export async function fetchApiVoid(endpoint: string, options?: RequestInit): Promise<void> {
  await apiFetch(endpoint, options);
}
