// LLM API 클라이언트

import type {
  CommandsResponse,
  SpecsListResponse,
  ProvidersResponse,
  FileEvent,
  ExecuteRequest,
  ExecuteResponse,
} from "../types/llm";

const API_BASE = "/api/llm";

/** 사용 가능한 명령어 목록 조회 */
export async function fetchLlmCommands(): Promise<CommandsResponse> {
  const response = await fetch(`${API_BASE}/commands`);
  if (!response.ok) {
    throw new Error(`Failed to fetch commands: ${response.statusText}`);
  }
  return response.json();
}

/** 사용 가능한 스펙 목록 조회 */
export async function fetchLlmSpecs(): Promise<SpecsListResponse> {
  const response = await fetch(`${API_BASE}/specs`);
  if (!response.ok) {
    throw new Error(`Failed to fetch specs: ${response.statusText}`);
  }
  return response.json();
}

/** LLM 제공자 목록 조회 */
export async function fetchLlmProviders(): Promise<ProvidersResponse> {
  const response = await fetch(`${API_BASE}/providers`);
  if (!response.ok) {
    throw new Error(`Failed to fetch providers: ${response.statusText}`);
  }
  return response.json();
}

/** LLM 명령어 실행 (JSON 응답) */
export async function executeLlmCommandJson(
  request: ExecuteRequest
): Promise<ExecuteResponse> {
  const response = await fetch(`${API_BASE}/execute`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw new Error(`Failed to execute command: ${response.statusText}`);
  }

  return response.json();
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

  const eventSource = new EventSource(`${API_BASE}/execute?${params}`);

  // Status 이벤트
  eventSource.addEventListener("status", (event) => {
    callbacks.onStatus(event.data);
  });

  // Chunk 이벤트 (LLM 응답 청크)
  eventSource.addEventListener("chunk", (event) => {
    callbacks.onChunk(event.data);
  });

  // File 이벤트 (파일 생성/수정)
  eventSource.addEventListener("file", (event) => {
    try {
      const file = JSON.parse(event.data) as FileEvent;
      callbacks.onFile(file);
    } catch (e) {
      console.error("Failed to parse file event:", e);
    }
  });

  // Error 이벤트
  eventSource.addEventListener("error", (event) => {
    // SSE error 이벤트와 커스텀 error 이벤트 구분
    if (event instanceof MessageEvent && event.data) {
      callbacks.onError(event.data);
    } else {
      // 연결 오류
      callbacks.onError("Connection error");
    }
    eventSource.close();
  });

  // Done 이벤트
  eventSource.addEventListener("done", () => {
    callbacks.onDone();
    eventSource.close();
  });

  // Cleanup 함수 반환
  return () => {
    eventSource.close();
  };
}
