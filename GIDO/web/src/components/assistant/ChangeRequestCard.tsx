import { FileEdit, Tag, CheckCircle, XCircle, Clock3 } from 'lucide-react';
import clsx from 'clsx';

interface ChangeRequestData {
  cr_id: string;
  spec_id: string;
  request: string;
  suggested_requirements: string;
  tier: string;
  status: '대기중' | '승인됨' | '반려됨';
}

interface ChangeRequestCardProps {
  data: ChangeRequestData;
  onApprove?: (crId: string) => void;
  onReject?: (crId: string) => void;
}

const statusConfig = {
  '대기중': {
    icon: Clock3,
    color: '',
    bg: ' dark:/20',
    border: ' dark:',
  },
  '승인됨': {
    icon: CheckCircle,
    color: '',
    bg: ' dark:/20',
    border: ' dark:',
  },
  '반려됨': {
    icon: XCircle,
    color: '',
    bg: ' dark:/20',
    border: ' dark:',
  },
};

const tierColors: Record<string, string> = {
  MVP: '  dark:/30 dark:',
  Core: '  dark:/30 dark:',
  Product: '  dark:/30 dark:',
};

export function ChangeRequestCard({ data, onApprove, onReject }: ChangeRequestCardProps) {
  const status = statusConfig[data.status] || statusConfig['대기중'];
  const StatusIcon = status.icon;

  return (
    <div className={clsx(
      ' border p-4 space-y-3',
      status.bg,
      status.border
    )}>
      {/* 헤더 */}
      <div className="flex items-start justify-between">
        <div className="flex items-center gap-2">
          <FileEdit className="w-5 h-5 " />
          <span className="font-mono text-sm font-medium text-gray-700 dark:text-gray-300">
            {data.cr_id}
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          <StatusIcon className={clsx('w-4 h-4', status.color)} />
          <span className={clsx('text-sm font-medium', status.color)}>
            {data.status}
          </span>
        </div>
      </div>

      {/* 메타 정보 */}
      <div className="flex items-center gap-4 text-xs text-gray-500 dark:text-gray-400">
        <div className="flex items-center gap-1">
          <Tag className="w-3.5 h-3.5" />
          <span>{data.spec_id}</span>
        </div>
        <div className={clsx(
          'px-2 py-0.5  text-xs font-medium',
          tierColors[data.tier] || 'bg-gray-100 text-gray-600'
        )}>
          {data.tier}
        </div>
      </div>

      {/* 요청 내용 */}
      <div className="space-y-1">
        <p className="text-sm font-medium text-gray-700 dark:text-gray-300">
          요청 내용
        </p>
        <p className="text-sm text-gray-600 dark:text-gray-400">
          {data.request}
        </p>
      </div>

      {/* 제안된 요구사항 */}
      <div className="space-y-1">
        <p className="text-sm font-medium text-gray-700 dark:text-gray-300">
          제안된 요구사항
        </p>
        <div className="p-2 rounded bg-white/50 dark:bg-gray-800/50 text-sm text-gray-600 dark:text-gray-400 font-mono whitespace-pre-wrap">
          {data.suggested_requirements}
        </div>
      </div>

      {/* 액션 버튼 (대기중일 때만 표시) */}
      {data.status === '대기중' && (onApprove || onReject) && (
        <div className="flex gap-2 pt-2 border-t border-gray-200 dark:border-gray-700">
          {onApprove && (
            <button
              onClick={() = aria-label="button"> onApprove(data.cr_id)}
              className="flex-1 flex items-center justify-center gap-1.5 px-3 py-1.5   hover: text-white text-sm font-medium transition-colors"
            >
              <CheckCircle className="w-4 h-4" />
              승인
            </button>
          )}
          {onReject && (
            <button
              onClick={() = aria-label="button"> onReject(data.cr_id)}
              className="flex-1 flex items-center justify-center gap-1.5 px-3 py-1.5   hover: text-white text-sm font-medium transition-colors"
            >
              <XCircle className="w-4 h-4" />
              반려
            </button>
          )}
        </div>
      )}
    </div>
  );
}
