import { useState, useCallback, useEffect } from 'react';

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: string;
}

interface AssistantState {
  messages: Message[];
  isLoading: boolean;
  error: string | null;
}

// 세션 ID 생성
function generateSessionId(): string {
  return `session-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

export function useAssistant(specId: string) {
  const [state, setState] = useState<AssistantState>({
    messages: [],
    isLoading: false,
    error: null,
  });

  const [sessionId] = useState(() => generateSessionId());

  // 스펙 변경 시 대화 초기화
  useEffect(() => {
    setState({
      messages: [],
      isLoading: false,
      error: null,
    });
  }, [specId]);

  // 메시지 전송
  const send = useCallback(async (message: string) => {
    if (!specId || !message.trim()) return;

    // 사용자 메시지 추가
    const userMessage: Message = {
      role: 'user',
      content: message,
      timestamp: new Date().toISOString(),
    };

    setState(prev => ({
      ...prev,
      messages: [...prev.messages, userMessage],
      isLoading: true,
      error: null,
    }));

    try {
      const response = await fetch('/api/assistant/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          session_id: sessionId,
          spec_id: specId,
          message: message,
        }),
      });

      if (!response.ok) {
        throw new Error('요청 실패');
      }

      const data = await response.json();

      // 어시스턴트 응답 추가
      const assistantMessage: Message = {
        role: 'assistant',
        content: data.message,
        timestamp: new Date().toISOString(),
      };

      setState(prev => ({
        ...prev,
        messages: [...prev.messages, assistantMessage],
        isLoading: false,
      }));
    } catch (err) {
      setState(prev => ({
        ...prev,
        isLoading: false,
        error: err instanceof Error ? err.message : '알 수 없는 오류',
      }));
    }
  }, [specId, sessionId]);

  // 대화 초기화
  const clear = useCallback(async () => {
    try {
      await fetch(`/api/assistant/clear/${sessionId}`, {
        method: 'POST',
      });
    } catch {
      // 실패해도 로컬 상태는 초기화
    }

    setState({
      messages: [],
      isLoading: false,
      error: null,
    });
  }, [sessionId]);

  return {
    messages: state.messages,
    isLoading: state.isLoading,
    error: state.error,
    send,
    clear,
  };
}
