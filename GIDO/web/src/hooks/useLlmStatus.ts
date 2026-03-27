import { useState, useEffect, useCallback } from 'react';

interface LlmStatus {
  online: boolean;
  provider: string | null;
  model: string | null;
}

async function fetchLlmStatus(): Promise<LlmStatus | null> {
  try {
    const response = await fetch('/api/assistant/status');
    if (response.ok) {
      return response.json();
    }
    return null;
  } catch (error) {
    console.error('Failed to fetch LLM status:', error);
    return null;
  }
}

export function useLlmStatus() {
  const [status, setStatus] = useState<LlmStatus>({
    online: false,
    provider: null,
    model: null,
  });

  const refetch = useCallback(() => {
    fetchLlmStatus().then(data => {
      if (data) setStatus(data);
    });
  }, []);

  useEffect(() => {
    fetchLlmStatus().then(data => {
      if (data) setStatus(data);
    });
  }, []);

  return { ...status, refetch };
}
