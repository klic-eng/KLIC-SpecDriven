import type { FixIssue } from '../../types/autofix';
import { CheckCircle2, XCircle, AlertTriangle, Info, Wand2 } from 'lucide-react';
import clsx from 'clsx';

const severityIcon = {
  error: <XCircle className="w-5 h-5 text-red-500" />,
  warning: <AlertTriangle className="w-5 h-5 text-yellow-500" />,
  suggestion: <Info className="w-5 h-5 text-blue-500" />,
  info: <Info className="w-5 h-5 text-gray-500" />,
};

const severityBadge = {
  error: 'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300',
  warning: 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-300',
  suggestion: 'bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300',
  info: 'bg-gray-100 dark:bg-gray-900/30 text-gray-700 dark:text-gray-300',
};

const issueTypeLabel = {
  ears_violation: 'EARS 형식',
  rfc_keyword_error: 'RFC 2119',
  missing_section: '누락된 섹션',
  ambiguous_term: '모호한 표현',
  duplicate_content: '중복 내용',
  id_format_error: 'ID 형식',
  missing_validation_criteria: '검증 기준',
  other: '기타',
};

interface FixCardProps {
  issue: FixIssue;
  selected?: boolean;
  onSelectChange?: (selected: boolean) => void;
  onPreview?: () => void;
}

export function FixCard({ issue, selected, onSelectChange, onPreview }: FixCardProps) {
  return (
    <div
      className={clsx(
        'p-4 rounded-xl border transition-all cursor-pointer hover:shadow-md',
        selected
          ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20'
          : 'border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800'
      )}
      onClick={() => onPreview?.()}
    >
      <div className="flex items-start gap-3">
        {/* 체크박스 */}
        {onSelectChange && (
          <input
            type="checkbox"
            checked={selected}
            onChange={(e) => {
              e.stopPropagation();
              onSelectChange(e.target.checked);
            }}
            className="mt-1 w-4 h-4 text-blue-600 rounded border-gray-300 focus:ring-blue-500"
            onClick={(e) => e.stopPropagation()}
          />
        )}

        {/* 아이콘 */}
        <div className="mt-0.5">{severityIcon[issue.severity]}</div>

        {/* 내용 */}
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-1">
            <h4 className="font-medium text-gray-900 dark:text-gray-100 truncate">
              {issue.title}
            </h4>
            <span
              className={clsx(
                'px-2 py-0.5 text-xs font-medium rounded',
                severityBadge[issue.severity]
              )}
            >
              {issueTypeLabel[issue.issue_type]}
            </span>
          </div>

          <p className="text-sm text-gray-600 dark:text-gray-400 mb-2">
            {issue.description}
          </p>

          {/* 메타 정보 */}
          <div className="flex items-center gap-3 text-xs text-gray-500 dark:text-gray-500">
            {issue.line && (
              <span>라인 {issue.line}</span>
            )}
            {issue.requirement_id && (
              <span className="font-mono">{issue.requirement_id}</span>
            )}
            <span className={clsx(
              'flex items-center gap-1',
              issue.auto_fixable ? 'text-green-600 dark:text-green-400' : 'text-orange-600 dark:text-orange-400'
            )}>
              {issue.auto_fixable ? (
                <>
                  <CheckCircle2 className="w-3 h-3" />
                  자동 수정 가능
                </>
              ) : (
                <>
                  <Wand2 className="w-3 h-3" />
                  LLM 생성 필요
                </>
              )}
            </span>
          </div>

          {/* 제안 미리보기 */}
          {issue.suggestion.content && (
            <div className="mt-3 p-3 bg-gray-50 dark:bg-gray-900/50 rounded-lg">
              <p className="text-xs text-gray-500 dark:text-gray-400 mb-1">제안:</p>
              <p className="text-sm font-mono text-gray-700 dark:text-gray-300 truncate">
                {issue.suggestion.content}
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
