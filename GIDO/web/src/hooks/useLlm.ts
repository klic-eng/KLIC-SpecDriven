// LLM SSE Streaming Hook

import { useState, useCallback, useRef } from "react";
import { useQuery } from "@tanstack/react-query";
import {
  fetchLlmCommands,
  fetchLlmSpecs,
  fetchLlmProviders,
  executeLlmCommand,
} from "../api/llm";
import type { LlmState } from "../types/llm";

/** 초기 상태 */
const initialState: LlmState = {
  status: "idle",
  statusMessage: "",
  chunks: [],
  files: [],
  error: null,
  provider: null,
};

/**
 * LLM 실행 훅
 *
 * SSE 스트리밍을 통한 LLM 명령어 실행을 관리합니다.
 */
export function useLlm() {
  const [state, setState] = useState<LlmState>(initialState);
  const cleanupRef = useRef<(() => void) | null>(null);

  /** 실행 함수 */
  const execute = useCallback(
    (command: string, specId: string, input?: string) => {
      // 이전 연결 정리
      if (cleanupRef.current) {
        cleanupRef.current();
        cleanupRef.current = null;
      }

      // 상태 초기화
      setState({
        status: "loading",
        statusMessage: "Connecting...",
        chunks: [],
        files: [],
        error: null,
        provider: null,
      });

      // SSE 연결 시작
      const cleanup = executeLlmCommand(command, specId, {
        onStatus: (status) => {
          const messages: Record<string, string> = {
            loading_command: "Loading command...",
            building_context: "Building context...",
            calling_llm: "Calling LLM...",
          };
          setState((prev) => ({
            ...prev,
            status: "streaming",
            statusMessage: messages[status] || status,
          }));
        },
        onChunk: (chunk) => {
          setState((prev) => ({
            ...prev,
            chunks: [...prev.chunks, chunk],
          }));
        },
        onFile: (file) => {
          setState((prev) => ({
            ...prev,
            files: [...prev.files, file],
          }));
        },
        onError: (error) => {
          setState((prev) => ({
            ...prev,
            status: "error",
            statusMessage: "Error",
            error,
          }));
        },
        onDone: () => {
          setState((prev) => ({
            ...prev,
            status: "done",
            statusMessage: "Complete",
          }));
        },
      }, input);

      cleanupRef.current = cleanup;

      // cleanup 반환
      return cleanup;
    },
    []
  );

  /** 중단 함수 */
  const abort = useCallback(() => {
    if (cleanupRef.current) {
      cleanupRef.current();
      cleanupRef.current = null;
      setState((prev) => ({
        ...prev,
        status: "idle",
        statusMessage: "Aborted",
      }));
    }
  }, []);

  /** 초기화 함수 */
  const reset = useCallback(() => {
    if (cleanupRef.current) {
      cleanupRef.current();
      cleanupRef.current = null;
    }
    setState(initialState);
  }, []);

  return {
    ...state,
    /** 전체 응답 (청크 결합) */
    fullResponse: state.chunks.join(""),
    /** 실행 중 여부 */
    isExecuting: state.status === "loading" || state.status === "streaming",
    /** 실행 함수 */
    execute,
    /** 중단 함수 */
    abort,
    /** 초기화 함수 */
    reset,
  };
}

/** 명령어 목록 훅 */
export function useLlmCommands() {
  return useQuery({
    queryKey: ["llm", "commands"],
    queryFn: fetchLlmCommands,
  });
}

/** 스펙 목록 훅 */
export function useLlmSpecs() {
  return useQuery({
    queryKey: ["llm", "specs"],
    queryFn: fetchLlmSpecs,
  });
}

/** 제공자 목록 훅 */
export function useLlmProviders() {
  return useQuery({
    queryKey: ["llm", "providers"],
    queryFn: fetchLlmProviders,
  });
}
