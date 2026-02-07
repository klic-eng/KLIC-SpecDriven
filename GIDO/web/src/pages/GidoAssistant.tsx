import { useState, useRef, useEffect } from 'react';
import { Bot, Send, Trash2 } from 'lucide-react';
import { ChatMessage } from '../components/assistant/ChatMessage';
import { QuickActions } from '../components/assistant/QuickActions';
import { SpecSelector } from '../components/llm/SpecSelector';
import { ThemeToggle } from '../components/common/ThemeToggle';
import { LlmStatusBadge } from '../components/assistant/LlmStatusBadge';
import { useLlmSpecs } from '../hooks/useLlm';
import { useAssistant } from '../hooks/useAssistant';
import { useLlmStatus } from '../hooks/useLlmStatus';

export function GidoAssistant() {
  const [selectedSpec, setSelectedSpec] = useState('');
  const [input, setInput] = useState('');
  const messagesEndRef = useRef<HTMLDivElement>(null);

  const { data: specsData, isLoading: specsLoading } = useLlmSpecs();
  const assistant = useAssistant(selectedSpec);
  const llmStatus = useLlmStatus();

  // 메시지 스크롤
  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [assistant.messages]);

  const handleSend = () => {
    if (!input.trim() || !selectedSpec || assistant.isLoading) return;
    assistant.send(input);
    setInput('');
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const handleQuickAction = (action: string) => {
    if (!selectedSpec) return;

    const prompts: Record<string, string> = {
      understand: '이 스펙에 대해 설명해줘',
      validate: '이 스펙에 문제가 있는지 검증해줘',
      gap: '구현 진행 상황을 알려줘',
      compliance: 'AI 기본법 준수 검사해줘',
      hada_think: 'HADA Think 워크플로우로 분석해줘',
      review: '리뷰 상태를 확인해줘',
    };

    if (prompts[action]) {
      assistant.send(prompts[action]);
    }
  };

  return (
    <div className="h-full flex flex-col">
      {/* 헤더 */}
      <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-full bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center">
            <Bot className="w-6 h-6 text-white" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <h1 className="text-xl font-bold text-gray-900 dark:text-white">
                GIDO Assistant
              </h1>
              {/* LLM 상태 배지 */}
              <LlmStatusBadge
                online={llmStatus.online}
                provider={llmStatus.provider ?? undefined}
                model={llmStatus.model ?? undefined}
                onClick={() => llmStatus.refetch()}
              />
            </div>
            <p className="text-sm text-gray-500 dark:text-gray-400">
              {llmStatus.online && llmStatus.provider
                ? `${llmStatus.provider} ${llmStatus.model} 연결됨`
                : '로컬 모드 - HADA Think는 온라인 전환 필요'}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-4">
          {/* 스펙 선택 */}
          <div className="w-64">
            {specsLoading ? (
              <div className="animate-pulse h-10 bg-gray-200 dark:bg-gray-700 rounded-lg" />
            ) : (
              <SpecSelector
                specs={specsData?.specs || []}
                value={selectedSpec}
                onChange={setSelectedSpec}
                disabled={assistant.isLoading}
              />
            )}
          </div>
          <ThemeToggle />
        </div>
      </div>

      {/* 퀵 액션 */}
      {selectedSpec && (
        <QuickActions
          onAction={handleQuickAction}
          disabled={assistant.isLoading}
        />
      )}

      {/* 대화 영역 */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4 bg-gray-50 dark:bg-gray-900">
        {!selectedSpec ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-4">
            <Bot className="w-16 h-16 opacity-50" />
            <p className="text-lg">스펙을 선택해주세요</p>
          </div>
        ) : assistant.messages.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-6">
            <div className="w-20 h-20 rounded-full bg-gradient-to-br from-blue-500/20 to-purple-600/20 flex items-center justify-center">
              <Bot className="w-10 h-10 text-blue-500" />
            </div>
            <div className="text-center">
              <p className="text-lg font-medium text-gray-600 dark:text-gray-300">
                {selectedSpec} 스펙에 대해 물어보세요
              </p>
              <p className="text-sm mt-2">
                상단의 퀵 액션 버튼을 사용하거나 직접 질문해보세요
              </p>
            </div>
          </div>
        ) : (
          <>
            {assistant.messages.map((msg, idx) => (
              <ChatMessage
                key={idx}
                role={msg.role}
                content={msg.content}
                timestamp={msg.timestamp}
              />
            ))}
            {assistant.isLoading && (
              <ChatMessage
                role="assistant"
                content=""
                isLoading
              />
            )}
            <div ref={messagesEndRef} />
          </>
        )}
      </div>

      {/* 입력 영역 */}
      <div className="p-4 border-t border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
        <div className="flex gap-3">
          <button
            onClick={() => assistant.clear()}
            disabled={assistant.messages.length === 0 || assistant.isLoading}
            className="p-3 rounded-lg bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-600 dark:text-gray-300 disabled:opacity-50 transition-colors"
            title="대화 초기화"
          >
            <Trash2 className="w-5 h-5" />
          </button>
          <div className="flex-1 relative">
            <textarea
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder={selectedSpec ? "메시지를 입력하세요..." : "먼저 스펙을 선택해주세요"}
              disabled={!selectedSpec || assistant.isLoading}
              rows={1}
              className="w-full px-4 py-3 pr-12 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-400 resize-none focus:ring-2 focus:ring-blue-500 focus:border-transparent disabled:opacity-50"
              style={{ minHeight: '48px', maxHeight: '120px' }}
            />
            <button
              onClick={handleSend}
              disabled={!input.trim() || !selectedSpec || assistant.isLoading}
              className="absolute right-2 top-1/2 -translate-y-1/2 p-2 rounded-lg bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white transition-colors disabled:cursor-not-allowed"
            >
              <Send className="w-5 h-5" />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
