import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { AlertCircle, CheckCircle2, ChevronDown, ChevronUp } from 'lucide-react';
import clsx from 'clsx';

export interface QualityGateStatus {
  passed: boolean;
  failed_count: number;
  failed_checks: FailedCheck[];
  timestamp: string;
  trust_score: number;
  test_coverage: number;
  mapping_coverage: number;
  summary: string;
}

export interface FailedCheck {
  check_name: string;
  expected: string;
  actual: string;
  severity: 'critical' | 'high' | 'medium' | 'low';
}

interface QualityGateWidgetProps {
  refetchInterval?: number;
}

async function fetchQualityGateStatus(): Promise<QualityGateStatus> {
  const response = await fetch('/api/quality/gate');
  if (!response.ok) {
    throw new Error(`Quality gate API failed: ${response.status}`);
  }
  return response.json();
}

export function QualityGateWidget({ refetchInterval = 30000 }: QualityGateWidgetProps) {
  const [isExpanded, setIsExpanded] = useState(false);

  const { data, isLoading, error, refetch } = useQuery<QualityGateStatus>({
    queryKey: ['quality-gate'],
    queryFn: fetchQualityGateStatus,
    refetchInterval,
  });

  if (isLoading) {
    return (
      <div className="p-6 rounded-xl border-2 border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
        <div className="flex items-center justify-between">
          <span className="text-sm font-medium text-gray-500 dark:text-gray-400">
            품질 게이트
          </span>
          <div className="w-5 h-5 border-2 border-gray-300 border-t-transparent rounded-full animate-spin" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div
        className={clsx(
          'p-6 rounded-xl border-2 bg-white dark:bg-gray-800 cursor-pointer',
          'border-red-500 bg-red-50 dark:bg-red-900/20'
        )}
        onClick={() => refetch()}
      >
        <div className="flex items-center justify-between">
          <span className="text-sm font-medium text-gray-500 dark:text-gray-400">
            품질 게이트
          </span>
          <div className="flex items-center gap-2 text-red-600 dark:text-red-400">
            <AlertCircle className="w-5 h-5" />
            <span className="text-sm font-medium">오류</span>
          </div>
        </div>
        <p className="mt-2 text-xs text-red-600 dark:text-red-400">
          {error instanceof Error ? error.message : '알 수 없는 오류'}
        </p>
        <p className="mt-1 text-xs text-gray-500 dark:text-gray-400">클릭하여 다시 시도</p>
      </div>
    );
  }

  const { passed, failed_count, failed_checks, trust_score } = data;

  const getSeverityColor = (severity: FailedCheck['severity']) => {
    switch (severity) {
      case 'critical':
        return 'text-red-600 dark:text-red-400 bg-red-50 dark:bg-red-900/20';
      case 'high':
        return 'text-orange-600 dark:text-orange-400 bg-orange-50 dark:bg-orange-900/20';
      case 'medium':
        return 'text-yellow-600 dark:text-yellow-400 bg-yellow-50 dark:bg-yellow-900/20';
      case 'low':
        return 'text-blue-600 dark:text-blue-400 bg-blue-50 dark:bg-blue-900/20';
      default:
        return 'text-gray-600 dark:text-gray-400 bg-gray-50 dark:bg-gray-900/20';
    }
  };

  return (
    <div
      className={clsx(
        'p-6 rounded-xl border-2 bg-white dark:bg-gray-800 transition-colors',
        passed
          ? 'border-green-500 bg-green-50 dark:bg-green-900/20'
          : 'border-red-500 bg-red-50 dark:bg-red-900/20',
        failed_checks.length > 0 && 'cursor-pointer'
      )}
      onClick={() => failed_checks.length > 0 && setIsExpanded(!isExpanded)}
    >
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-gray-500 dark:text-gray-400">
          품질 게이트
        </span>
        <div className="flex items-center gap-2">
          {passed ? (
            <>
              <CheckCircle2 className="w-5 h-5 text-green-600 dark:text-green-400" />
              <span className="text-sm font-bold text-green-600 dark:text-green-400">
                통과
              </span>
            </>
          ) : (
            <>
              <AlertCircle className="w-5 h-5 text-red-600 dark:text-red-400" />
              <span className="text-sm font-bold text-red-600 dark:text-red-400">
                실패
              </span>
              {failed_count > 0 && (
                <span className="text-sm text-red-600 dark:text-red-400">
                  ({failed_count})
                </span>
              )}
            </>
          )}
        </div>
      </div>

      {!passed && (
        <div className="mt-3 space-y-2">
          <div className="flex items-center justify-between text-xs">
            <span className="text-gray-600 dark:text-gray-400">TRUST 점수</span>
            <span
              className={clsx(
                'font-medium',
                trust_score >= 0.7
                  ? 'text-green-600 dark:text-green-400'
                  : trust_score >= 0.5
                    ? 'text-yellow-600 dark:text-yellow-400'
                    : 'text-red-600 dark:text-red-400'
              )}
            >
              {(trust_score * 100).toFixed(0)}%
            </span>
          </div>

          {isExpanded && failed_checks.length > 0 && (
            <div className="mt-3 pt-3 border-t border-gray-200 dark:border-gray-700">
              <div className="flex items-center justify-between mb-2">
                <span className="text-xs font-medium text-gray-600 dark:text-gray-400">
                  실패한 검사
                </span>
                <ChevronUp className="w-4 h-4 text-gray-400" />
              </div>
              <div className="space-y-2">
                {failed_checks.map((check, index) => (
                  <div
                    key={index}
                    className={clsx(
                      'p-2 rounded-lg text-xs',
                      getSeverityColor(check.severity)
                    )}
                  >
                    <div className="flex items-center justify-between mb-1">
                      <span className="font-medium">{check.check_name}</span>
                      <span className="text-[10px] uppercase opacity-75">
                        {check.severity}
                      </span>
                    </div>
                    <div className="opacity-90">
                      <div>예상: {check.expected}</div>
                      <div>실제: {check.actual}</div>
                    </div>
                  </div>
                ))}
              </div>
              <a
                href="/quality"
                className="mt-3 block text-xs text-teal-600 dark:text-teal-400 hover:underline"
                onClick={(e) => e.stopPropagation()}
              >
                품질 페이지에서 자세히 보기 →
              </a>
            </div>
          )}

          {failed_checks.length > 0 && !isExpanded && (
            <div className="flex items-center justify-center mt-2">
              <ChevronDown className="w-4 h-4 text-gray-400" />
            </div>
          )}
        </div>
      )}
    </div>
  );
}
