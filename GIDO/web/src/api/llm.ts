// LLM API 클라이언트

import type {
  CommandsResponse,
  SpecsListResponse,
  ProvidersResponse,
  FileEvent,
  ExecuteRequest,
  ExecuteResponse,
} from "../types/llm";
import { fetchApi } from './client';

/** 사용 가능한 명령어 목록 조회 */
export async function fetchLlmCommands(): Promise<CommandsResponse> {
  return fetchApi<CommandsResponse>('/llm/commands');
}

/** 사용 가능한 스펙 목록 조회 */
export async function fetchLlmSpecs(): Promise<SpecsListResponse> {
  return fetchApi<SpecsListResponse>('/llm/specs');
}

/** LLM 제공자 목록 조회 */
export async function fetchLlmProviders(): Promise<ProvidersResponse> {
  return fetchApi<ProvidersResponse>('/llm/providers');
}

/** LLM 명령어 실행 (JSON 응답) */
export async function executeLlmCommandJson(
  request: ExecuteRequest
): Promise<ExecuteResponse> {
  return fetchApi<ExecuteResponse>('/llm/execute', {
    method: 'POST',
    body: JSON.stringify(request),
  });
}

/** SSE 콜백 인터페이스 */
export interface SseCallbacks {
  onStatus: (status: string) => void;
  onChunk: (chunk: string) => void;
  onFile: (file: FileEvent) => void;
  onError: (error: string) => void;
  onDone: () => void;
}

/**
 * LLM 명령어 실행 (SSE 스트리밍)
 *
 * @param command 명령어 이름
 * @param specId 스펙 ID
 * @param callbacks SSE 이벤트 콜백
 * @param input 추가 입력 (선택)
 * @returns cleanup 함수
 */
export function executeLlmCommand(
  command: string,
  specId: string,
  callbacks: SseCallbacks,
  input?: string
): () => void {
  const params = new URLSearchParams({
    command,
    spec_id: specId,
  });

  if (input) {
    params.append("input", input);
  }

  const eventSource = new EventSource(`/api/llm/execute?${params}`);

  eventSource.addEventListener("status", (event) => {
    callbacks.onStatus(event.data);
  });

  eventSource.addEventListener("chunk", (event) => {
    callbacks.onChunk(event.data);
  });

  eventSource.addEventListener("file", (event) => {
    try {
      const file = JSON.parse(event.data) as FileEvent;
      callbacks.onFile(file);
    } catch (e) {
      console.error("Failed to parse file event:", e);
    }
  });

  eventSource.addEventListener("error", (event) => {
    if (event instanceof MessageEvent && event.data) {
      callbacks.onError(event.data);
    } else {
      callbacks.onError("Connection error");
    }
    eventSource.close();
  });

  eventSource.addEventListener("done", () => {
    callbacks.onDone();
    eventSource.close();
  });

  return () => {
    eventSource.close();
  };
}
