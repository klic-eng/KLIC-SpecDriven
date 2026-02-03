import MarkdownPreview from '@uiw/react-markdown-preview';
import { Circle, AlertCircle, Info, Check } from 'lucide-react';
import type { LlmStatus } from '../../types/llm';

interface Props {
  content: string;
  status: LlmStatus;
  statusMessage?: string;
}

export function StreamingResponse({ content, status, statusMessage }: Props) {
  return (
    <div className="flex flex-col h-full bg-white dark:bg-gray-900 rounded-xl border border-gray-200 dark:border-gray-700 shadow-lg overflow-hidden">
      {/* 상태 표시 헤더 */}
      <div className="flex items-center gap-3 px-5 py-3 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800">
        <StatusIndicator status={status} />
        <span className="text-sm font-semibold text-gray-700 dark:text-gray-300">
          {statusMessage || getStatusText(status)}
        </span>
        {status === 'streaming' && (
          <div className="flex gap-1 ml-auto">
            <span className="w-2 h-2 bg-blue-500 rounded-full animate-bounce" style={{ animationDelay: '0ms' }} />
            <span className="w-2 h-2 bg-blue-500 rounded-full animate-bounce" style={{ animationDelay: '150ms' }} />
            <span className="w-2 h-2 bg-blue-500 rounded-full animate-bounce" style={{ animationDelay: '300ms' }} />
          </div>
        )}
      </div>

      {/* 응답 내용 */}
      <div className="flex-1 overflow-y-auto">
        {content ? (
          <div className="p-5" data-color-mode="auto">
            <MarkdownPreview
              source={content}
              style={{
                backgroundColor: 'transparent',
                fontSize: '15px',
              }}
              wrapperElement={{
                'data-color-mode': 'light'
              }}
            />
            {status === 'streaming' && (
              <span className="inline-block w-2 h-5 bg-blue-500 animate-pulse rounded ml-1" />
            )}
          </div>
        ) : (
          <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-4 p-8">
            <div className="w-16 h-16 rounded-full bg-gray-100 dark:bg-gray-800 flex items-center justify-center">
              {status === 'idle' && <Info className="w-8 h-8" />}
              {status === 'loading' && <div className="w-8 h-8 border-4 border-blue-500 border-t-transparent rounded-full animate-spin" />}
              {status === 'error' && <AlertCircle className="w-8 h-8 text-red-500" />}
            </div>
            <span className="text-lg font-medium">
              {status === 'idle' && '명령어를 선택하고 실행하세요'}
              {status === 'loading' && '연결 중...'}
              {status === 'error' && '오류가 발생했습니다'}
            </span>
          </div>
        )}
      </div>
    </div>
  );
}

function StatusIndicator({ status }: { status: LlmStatus }) {
  const config: Record<LlmStatus, { color: string; icon: React.ReactNode }> = {
    idle: {
      color: 'bg-gray-400',
      icon: <Circle className="w-3 h-3" />
    },
    loading: {
      color: 'bg-yellow-400 animate-pulse',
      icon: <div className="w-3 h-3 border-2 border-white border-t-transparent rounded-full animate-spin" />
    },
    streaming: {
      color: 'bg-blue-500',
      icon: <div className="w-3 h-3 border-2 border-white border-t-transparent rounded-full animate-spin" />
    },
    done: {
      color: 'bg-green-500',
      icon: <Check className="w-3 h-3 text-white" />
    },
    error: {
      color: 'bg-red-500',
      icon: <AlertCircle className="w-3 h-3 text-white" />
    },
  };

  const { color, icon } = config[status];

  return (
    <span className={`w-6 h-6 rounded-full ${color} flex items-center justify-center shadow-sm`}>
      {icon}
    </span>
  );
}

function getStatusText(status: LlmStatus): string {
  const texts: Record<LlmStatus, string> = {
    idle: '대기 중',
    loading: '연결 중...',
    streaming: 'AI 응답 수신 중...',
    done: '완료',
    error: '오류 발생',
  };
  return texts[status];
}
