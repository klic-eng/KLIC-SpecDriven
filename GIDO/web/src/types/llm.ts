// LLM 타입 정의

/** 명령어 정보 */
export interface CommandInfo {
  name: string;
  description: string;
}

/** 명령어 목록 응답 */
export interface CommandsResponse {
  commands: CommandInfo[];
}

/** 스펙 목록 응답 */
export interface SpecsListResponse {
  specs: string[];
}

/** LLM 제공자 정보 */
export interface ProviderInfo {
  name: string;
  available: boolean;
}

/** 제공자 목록 응답 */
export interface ProvidersResponse {
  available: ProviderInfo[];
  current: string | null;
}

/** 파일 이벤트 */
export interface FileEvent {
  action: "create" | "update";
  path: string;
  content: string;
}

/** SSE 이벤트 타입 */
export type SseEventType = "status" | "chunk" | "file" | "error" | "done";

/** SSE 이벤트 데이터 */
export interface SseEvent {
  event: SseEventType;
  data: string | FileEvent;
}

/** LLM 실행 상태 */
export type LlmStatus = "idle" | "loading" | "streaming" | "done" | "error";

/** LLM 상태 */
export interface LlmState {
  status: LlmStatus;
  statusMessage: string;
  chunks: string[];
  files: FileEvent[];
  error: string | null;
  provider: string | null;
}

/** LLM 실행 요청 */
export interface ExecuteRequest {
  command: string;
  spec_id: string;
  input?: string;
  provider?: string;
}

/** LLM 실행 응답 (JSON) */
export interface ExecuteResponse {
  success: boolean;
  response: string;
  files: FileEvent[];
  error: string | null;
  provider: string;
}
