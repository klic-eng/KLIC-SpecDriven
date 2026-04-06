import { useState } from 'react';
import {
  FileText,
  CheckCircle,
  XCircle,
  Clock,
  Search,
  MessageSquare,
  ChevronDown,
  ChevronUp,
  Sparkles,
} from 'lucide-react';
import clsx from 'clsx';

type ReviewStatus = '초안' | '검토중' | '승인' | '구현완료' | '반려';

interface ReviewEntry {
  date: string;
  reviewer: string;
  action: string;
  comment: string;
}

interface ChangeRequest {
  id: string;
  requester: string;
  request: string;
  status: '대기중' | '승인됨' | '반려됨';
  created_at: string;
}

interface ReviewData {
  current_status: ReviewStatus;
  reviews: ReviewEntry[];
  change_requests: ChangeRequest[];
}

interface ReviewPanelProps {
  specId: string;
  data: ReviewData;
  onStartReview?: () => void;
  onApprove?: (comment: string) => void;
  onReject?: (comment: string) => void;
}

const statusConfig: Record<ReviewStatus, { icon: React.ElementType; color: string; bg: string }> = {
  '초안': { icon: FileText, color: 'text-gray-500', bg: 'bg-gray-100 dark:bg-gray-700' },
  '검토중': { icon: Search, color: 'text-blue-500', bg: 'bg-blue-100 dark:bg-blue-900/30' },
  '승인': { icon: CheckCircle, color: 'text-green-500', bg: 'bg-green-100 dark:bg-green-900/30' },
  '구현완료': { icon: Sparkles, color: 'text-purple-500', bg: 'bg-purple-100 dark:bg-purple-900/30' },
  '반려': { icon: XCircle, color: 'text-red-500', bg: 'bg-red-100 dark:bg-red-900/30' },
};

export function ReviewPanel({
  specId,
  data,
  onStartReview,
  onApprove,
  onReject,
}: ReviewPanelProps) {
  const [comment, setComment] = useState('');
  const [showHistory, setShowHistory] = useState(false);
  const [showChangeRequests, setShowChangeRequests] = useState(false);

  const status = data.current_status || '초안';
  const config = statusConfig[status] || statusConfig['초안'];
  const StatusIcon = config.icon;

  const pendingCRs = data.change_requests?.filter(cr => cr.status === '대기중') || [];

  return (
    <div className="rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 overflow-hidden">
      {/* 헤더 */}
      <div className={clsx('px-4 py-3 border-b border-gray-200 dark:border-gray-700', config.bg)}>
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <StatusIcon className={clsx('w-5 h-5', config.color)} />
            <span className="font-medium text-gray-900 dark:text-white">
              {specId}
            </span>
          </div>
          <span className={clsx(
            'px-2.5 py-0.5 rounded-full text-sm font-medium',
            config.color,
            config.bg
          )}>
            {status}
          </span>
        </div>
      </div>

      {/* 액션 영역 */}
      <div className="p-4 space-y-4">
        {/* 초안 상태: 검토 시작 버튼 */}
        {(status === '초안' || status === '반려') && onStartReview && (
          <button
            onClick={onStartReview}
            className="w-full flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-blue-500 hover:bg-blue-600 text-white font-medium transition-colors"
           aria-label="button">
            <Search className="w-4 h-4" />
            검토 시작
          </button>
        )}

        {/* 검토중 상태: 승인/반려 버튼 */}
        {status === '검토중' && (
          <>
            <div className="space-y-2">
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
                코멘트 (선택)
              </label>
              <textarea
                value={comment}
                onChange={(e) => setComment(e.target.value)}
                placeholder="리뷰 코멘트를 입력하세요..."
                className="w-full px-3 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-400 resize-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                rows={2}
              />
            </div>
            <div className="flex gap-2">
              {onApprove && (
                <button
                  onClick={() => onApprove(comment)}
                  className="flex-1 flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-green-500 hover:bg-green-600 text-white font-medium transition-colors"
                >
                  <CheckCircle className="w-4 h-4" />
                  승인
                </button>
              )}
              {onReject && (
                <button
                  onClick={() => {
                    if (!comment.trim()) {
                      alert('반려 시 사유를 입력해주세요.');
                      return;
                    }
                    onReject(comment);
                  }}
                  className="flex-1 flex items-center justify-center gap-2 px-4 py-2.5 rounded-lg bg-red-500 hover:bg-red-600 text-white font-medium transition-colors"
                >
                  <XCircle className="w-4 h-4" />
                  반려
                </button>
              )}
            </div>
          </>
        )}

        {/* 승인됨/구현완료 상태 */}
        {(status === '승인' || status === '구현완료') && (
          <div className="text-center py-4">
            <CheckCircle className="w-12 h-12 text-green-500 mx-auto mb-2" />
            <p className="text-gray-600 dark:text-gray-400">
              {status === '승인' ? '스펙이 승인되었습니다.' : '구현이 완료되었습니다.'}
            </p>
          </div>
        )}
      </div>

      {/* 대기 중인 수정 요청 */}
      {pendingCRs.length > 0 && (
        <div className="border-t border-gray-200 dark:border-gray-700">
          <button
            onClick={() => setShowChangeRequests(!showChangeRequests)}
            className="w-full px-4 py-3 flex items-center justify-between text-left hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors"
          >
            <span className="flex items-center gap-2 text-sm font-medium text-gray-700 dark:text-gray-300">
              <MessageSquare className="w-4 h-4" />
              대기 중인 수정 요청 ({pendingCRs.length})
            </span>
            {showChangeRequests ? (
              <ChevronUp className="w-4 h-4 text-gray-400" />
            ) : (
              <ChevronDown className="w-4 h-4 text-gray-400" />
            )}
          </button>
          {showChangeRequests && (
            <div className="px-4 pb-3 space-y-2">
              {pendingCRs.map((cr) => (
                <div
                  key={cr.id}
                  className="p-2 rounded bg-yellow-50 dark:bg-yellow-900/20 text-sm"
                >
                  <div className="flex items-center justify-between mb-1">
                    <span className="font-mono text-xs text-gray-500">{cr.id}</span>
                    <span className="text-xs text-yellow-600 dark:text-yellow-400">대기중</span>
                  </div>
                  <p className="text-gray-700 dark:text-gray-300">{cr.request}</p>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* 리뷰 히스토리 */}
      {data.reviews && data.reviews.length > 0 && (
        <div className="border-t border-gray-200 dark:border-gray-700">
          <button
            onClick={() => setShowHistory(!showHistory)}
            className="w-full px-4 py-3 flex items-center justify-between text-left hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors"
          >
            <span className="flex items-center gap-2 text-sm font-medium text-gray-700 dark:text-gray-300">
              <Clock className="w-4 h-4" />
              리뷰 히스토리 ({data.reviews.length})
            </span>
            {showHistory ? (
              <ChevronUp className="w-4 h-4 text-gray-400" />
            ) : (
              <ChevronDown className="w-4 h-4 text-gray-400" />
            )}
          </button>
          {showHistory && (
            <div className="px-4 pb-3 space-y-2">
              {[...data.reviews].reverse().slice(0, 5).map((review, idx) => (
                <div
                  key={idx}
                  className="p-2 rounded bg-gray-50 dark:bg-gray-700/50 text-sm"
                >
                  <div className="flex items-center justify-between mb-1">
                    <span className="text-xs text-gray-500">{review.date}</span>
                    <span className={clsx(
                      'text-xs font-medium',
                      review.action === '승인' ? 'text-green-600' :
                      review.action === '반려' ? 'text-red-600' :
                      'text-gray-500'
                    )}>
                      {review.action}
                    </span>
                  </div>
                  <p className="text-xs text-gray-500 mb-1">{review.reviewer}</p>
                  {review.comment && (
                    <p className="text-gray-700 dark:text-gray-300 italic">
                      "{review.comment}"
                    </p>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
