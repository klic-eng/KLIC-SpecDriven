import type { FixIssue } from '../../types/autofix';
import { X, DiffIcon } from 'lucide-react';
import clsx from 'clsx';

interface FixPreviewProps {
  issue: FixIssue | null;
  onClose: () => void;
  onApply?: () => void;
}

export function FixPreview({ issue, onClose, onApply }: FixPreviewProps) {
  if (!issue) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50">
      <div className="w-full max-w-3xl max-h-[80vh] overflow-auto bg-white dark:bg-gray-800 rounded-xl shadow-xl">
        {/* 헤더 */}
        <div className="sticky top-0 z-10 flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
          <div>
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              {issue.title}
            </h3>
            {issue.line && (
              <p className="text-sm text-gray-500 dark:text-gray-400">
                라인 {issue.line}
                {issue.requirement_id && ` • ${issue.requirement_id}`}
              </p>
            )}
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
           aria-label="button">
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        {/* 내용 */}
        <div className="p-6 space-y-6">
          {/* 설명 */}
          <div>
            <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
              설명
            </h4>
            <p className="text-gray-600 dark:text-gray-400">
              {issue.description}
            </p>
          </div>

          {/* 원본 내용 */}
          {issue.original_content && (
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                원본 내용
              </h4>
              <div className="p-4 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
                <pre className="text-sm font-mono text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
                  {issue.original_content}
                </pre>
              </div>
            </div>
          )}

          {/* 수정 제안 */}
          <div>
            <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2 flex items-center gap-2">
              <DiffIcon className="w-4 h-4" />
              수정 제안
            </h4>
            <div className="p-4 bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg">
              <pre className="text-sm font-mono text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
                {issue.suggestion.content}
              </pre>
            </div>
          </div>

          {/* 이유 */}
          {issue.suggestion.reason && (
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                수정 이유
              </h4>
              <p className="text-sm text-gray-600 dark:text-gray-400">
                {issue.suggestion.reason}
              </p>
            </div>
          )}

          {/* 예상 효과 */}
          {issue.suggestion.expected_effect && (
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                예상 효과
              </h4>
              <p className="text-sm text-gray-600 dark:text-gray-400">
                {issue.suggestion.expected_effect}
              </p>
            </div>
          )}

          {/* 대안 */}
          {issue.suggestion.alternatives.length > 0 && (
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                대안
              </h4>
              <div className="space-y-2">
                {issue.suggestion.alternatives.map((alt, idx) => (
                  <details
                    key={alt.id}
                    className="group"
                  >
                    <summary className="cursor-pointer p-3 bg-gray-50 dark:bg-gray-900/50 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors">
                      <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
                        대안 {idx + 1}: {alt.description}
                      </span>
                    </summary>
                    <div className="mt-2 ml-4 p-3 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg">
                      <pre className="text-sm font-mono text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
                        {alt.content}
                      </pre>
                    </div>
                  </details>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* 푸터 */}
        <div className="sticky bottom-0 flex items-center justify-end gap-3 p-4 border-t border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
          <button
            onClick={onClose}
            className="px-4 py-2 text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
           aria-label="button">
            닫기
          </button>
          {onApply && (
            <button
              onClick={onApply}
              className={clsx(
                'px-4 py-2 rounded-lg transition-colors',
                issue.auto_fixable
                  ? 'bg-blue-500 hover:bg-blue-600 text-white'
                  : 'bg-purple-500 hover:bg-purple-600 text-white'
              )}
             aria-label="button">
              {issue.auto_fixable ? '자동 수정 적용' : 'LLM으로 생성'}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
