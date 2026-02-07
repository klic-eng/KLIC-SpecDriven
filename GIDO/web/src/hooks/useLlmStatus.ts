import { useState, useEffect } from 'react';

interface LlmStatus {
  online: boolean;
  provider: string | null;
  model: string | null;
}

export function useLlmStatus() {
  const [status, setStatus] = useState<LlmStatus>({
    online: false,
    provider: null,
    model: null,
  });

  const refetch = async () => {
    try {
      const response = await fetch('/api/assistant/status');
      if (response.ok) {
        const data = await response.json();
        setStatus(data);
      }
    } catch (error) {
      console.error('Failed to fetch LLM status:', error);
    }
  };

  useEffect(() => {
    refetch();
  }, []);

  return { ...status, refetch };
}
