import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import type { LlmStatus } from '../../types/llm';

interface Props {
  content: string;
  status: LlmStatus;
  statusMessage?: string;
}

export function StreamingResponse({ content, status, statusMessage }: Props) {
  return (
    <div className="flex flex-col h-full bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700">
      {/* 상태 표시 */}
      <div className="flex items-center gap-2 px-4 py-2 border-b border-gray-200 dark:border-gray-700">
        <StatusIndicator status={status} />
        <span className="text-sm text-gray-600 dark:text-gray-400">
          {statusMessage || getStatusText(status)}
        </span>
      </div>

      {/* 응답 내용 */}
      <div className="flex-1 overflow-y-auto p-4">
        {content ? (
          <div className="prose dark:prose-invert max-w-none">
            <ReactMarkdown remarkPlugins={[remarkGfm]}>{content}</ReactMarkdown>
            {status === 'streaming' && (
              <span className="inline-block w-2 h-5 bg-blue-500 animate-pulse ml-1" />
            )}
          </div>
        ) : (
          <div className="flex items-center justify-center h-full text-gray-400">
            {status === 'idle' && '명령어를 선택하고 실행하세요'}
            {status === 'loading' && '연결 중...'}
            {status === 'error' && '오류가 발생했습니다'}
          </div>
        )}
      </div>
    </div>
  );
}

function StatusIndicator({ status }: { status: LlmStatus }) {
  const colors: Record<LlmStatus, string> = {
    idle: 'bg-gray-400',
    loading: 'bg-yellow-400 animate-pulse',
    streaming: 'bg-blue-500 animate-pulse',
    done: 'bg-green-500',
    error: 'bg-red-500',
  };

  return (
    <span className={`w-2 h-2 rounded-full ${colors[status]}`} />
  );
}

function getStatusText(status: LlmStatus): string {
  const texts: Record<LlmStatus, string> = {
    idle: '대기 중',
    loading: '연결 중...',
    streaming: '응답 수신 중...',
    done: '완료',
    error: '오류',
  };
  return texts[status];
}
