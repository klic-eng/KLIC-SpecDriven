import { useState } from 'react';
import { Bot, Play, Square, RotateCcw } from 'lucide-react';
import { useLlm, useLlmCommands, useLlmSpecs, useLlmProviders } from '../hooks/useLlm';
import { CommandSelector } from '../components/llm/CommandSelector';
import { SpecSelector } from '../components/llm/SpecSelector';
import { StreamingResponse } from '../components/llm/StreamingResponse';
import { FilePreview } from '../components/llm/FilePreview';

export function LlmConsole() {
  const [selectedCommand, setSelectedCommand] = useState('');
  const [selectedSpec, setSelectedSpec] = useState('');
  const [input, setInput] = useState('');

  const { data: commandsData, isLoading: commandsLoading } = useLlmCommands();
  const { data: specsData, isLoading: specsLoading } = useLlmSpecs();
  const { data: providersData } = useLlmProviders();

  const llm = useLlm();

  const handleExecute = () => {
    if (!selectedCommand || !selectedSpec) return;
    llm.execute(selectedCommand, selectedSpec, input || undefined);
  };

  const handleStop = () => {
    llm.abort();
  };

  const handleReset = () => {
    llm.reset();
    setInput('');
  };

  const canExecute =
    selectedCommand && selectedSpec && !llm.isExecuting;

  return (
    <div className="h-full flex flex-col">
      {/* 헤더 */}
      <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 dark:border-gray-700">
        <div className="flex items-center gap-3">
          <Bot className="w-6 h-6 text-blue-500" />
          <h1 className="text-xl font-bold text-gray-900 dark:text-white">
            LLM Console
          </h1>
        </div>
        <div className="flex items-center gap-2 text-sm text-gray-500 dark:text-gray-400">
          <span>Provider:</span>
          <span className="px-2 py-1 bg-gray-100 dark:bg-gray-700 rounded">
            {providersData?.current || 'Not configured'}
          </span>
        </div>
      </div>

      {/* 메인 컨텐츠 */}
      <div className="flex-1 grid grid-cols-[300px_1fr] gap-4 p-4 overflow-hidden">
        {/* 왼쪽 패널 */}
        <div className="flex flex-col gap-4 overflow-y-auto">
          {/* 명령어 선택 */}
          {commandsLoading ? (
            <div className="animate-pulse h-32 bg-gray-200 dark:bg-gray-700 rounded-lg" />
          ) : (
            <CommandSelector
              commands={commandsData?.commands || []}
              value={selectedCommand}
              onChange={setSelectedCommand}
              disabled={llm.isExecuting}
            />
          )}

          {/* 스펙 선택 */}
          {specsLoading ? (
            <div className="animate-pulse h-10 bg-gray-200 dark:bg-gray-700 rounded-lg" />
          ) : (
            <SpecSelector
              specs={specsData?.specs || []}
              value={selectedSpec}
              onChange={setSelectedSpec}
              disabled={llm.isExecuting}
            />
          )}

          {/* 추가 입력 */}
          <div className="space-y-2">
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
              추가 입력 (선택)
            </label>
            <textarea
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="추가 지시사항을 입력하세요..."
              disabled={llm.isExecuting}
              className="w-full h-24 px-3 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-700 dark:text-gray-300 placeholder-gray-400 resize-none focus:ring-2 focus:ring-blue-500 focus:border-transparent disabled:opacity-50"
            />
          </div>

          {/* 실행 버튼 */}
          <div className="flex gap-2">
            {llm.isExecuting ? (
              <button
                onClick={handleStop}
                className="flex-1 flex items-center justify-center gap-2 px-4 py-3 bg-red-500 hover:bg-red-600 text-white rounded-lg transition-colors"
              >
                <Square className="w-5 h-5" />
                중지
              </button>
            ) : (
              <button
                onClick={handleExecute}
                disabled={!canExecute}
                className="flex-1 flex items-center justify-center gap-2 px-4 py-3 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-400 text-white rounded-lg transition-colors disabled:cursor-not-allowed"
              >
                <Play className="w-5 h-5" />
                실행
              </button>
            )}
            <button
              onClick={handleReset}
              disabled={llm.isExecuting}
              className="px-4 py-3 bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 text-gray-700 dark:text-gray-300 rounded-lg transition-colors disabled:opacity-50"
              title="초기화"
            >
              <RotateCcw className="w-5 h-5" />
            </button>
          </div>

          {/* 오류 표시 */}
          {llm.error && (
            <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
              <p className="text-sm text-red-600 dark:text-red-400">
                {llm.error}
              </p>
            </div>
          )}
        </div>

        {/* 오른쪽 패널 */}
        <div className="flex flex-col gap-4 overflow-hidden">
          {/* 응답 영역 */}
          <div className="flex-1 min-h-0">
            <StreamingResponse
              content={llm.fullResponse}
              status={llm.status}
              statusMessage={llm.statusMessage}
            />
          </div>

          {/* 생성된 파일 */}
          {llm.files.length > 0 && (
            <div className="max-h-48 overflow-y-auto">
              <FilePreview files={llm.files} />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
