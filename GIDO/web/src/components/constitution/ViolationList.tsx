import { Link } from 'react-router-dom';
import { AlertTriangle, AlertCircle, Info, XCircle } from 'lucide-react';
import clsx from 'clsx';
import type { Violation, Severity } from '../../types/constitution';

interface ViolationListProps {
  violations: Violation[];
}

const severityConfig: Record<Severity, { icon: typeof AlertCircle; className: string; bgClass: string }> = {
  absolute: {
    icon: XCircle,
    className: 'text-red-700 dark:text-red-300',
    bgClass: 'bg-red-100 dark:bg-red-900/30 border-red-300 dark:border-red-700',
  },
  critical: {
    icon: XCircle,
    className: 'text-red-600 dark:text-red-400',
    bgClass: 'bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800',
  },
  high: {
    icon: AlertCircle,
    className: 'text-orange-600 dark:text-orange-400',
    bgClass: 'bg-orange-50 dark:bg-orange-900/20 border-orange-200 dark:border-orange-800',
  },
  error: {
    icon: AlertCircle,
    className: 'text-orange-600 dark:text-orange-400',
    bgClass: 'bg-orange-50 dark:bg-orange-900/20 border-orange-200 dark:border-orange-800',
  },
  medium: {
    icon: AlertTriangle,
    className: 'text-yellow-600 dark:text-yellow-400',
    bgClass: 'bg-yellow-50 dark:bg-yellow-900/20 border-yellow-200 dark:border-yellow-800',
  },
  warning: {
    icon: AlertTriangle,
    className: 'text-yellow-600 dark:text-yellow-400',
    bgClass: 'bg-yellow-50 dark:bg-yellow-900/20 border-yellow-200 dark:border-yellow-800',
  },
  low: {
    icon: Info,
    className: 'text-blue-600 dark:text-blue-400',
    bgClass: 'bg-blue-50 dark:bg-blue-900/20 border-blue-200 dark:border-blue-800',
  },
  info: {
    icon: Info,
    className: 'text-blue-600 dark:text-blue-400',
    bgClass: 'bg-blue-50 dark:bg-blue-900/20 border-blue-200 dark:border-blue-800',
  },
};

export function ViolationList({ violations }: ViolationListProps) {
  if (violations.length === 0) {
    return (
      <div className="text-center py-8 text-green-600 dark:text-green-400">
        <div className="text-4xl mb-2">🟢</div>
        <p className="font-medium">모든 규칙을 준수하고 있습니다!</p>
      </div>
    );
  }

  // 심각도별 정렬
  const sortedViolations = [...violations].sort((a, b) => {
    const order: Severity[] = ['critical', 'error', 'warning', 'info'];
    return order.indexOf(a.severity) - order.indexOf(b.severity);
  });

  return (
    <div className="space-y-3">
      {sortedViolations.map((violation, index) => {
        const config = severityConfig[violation.severity];
        const Icon = config.icon;

        return (
          <div
            key={`${violation.rule_id}-${index}`}
            className={clsx(
              'p-4 rounded-lg border',
              config.bgClass
            )}
          >
            <div className="flex items-start gap-3">
              <Icon className={clsx('w-5 h-5 mt-0.5 shrink-0', config.className)} />
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 mb-1">
                  <span className="font-mono text-sm font-medium text-gray-900 dark:text-gray-100">
                    {violation.rule_id}
                  </span>
                  <Link
                    to={`/specs/${violation.spec_id}`}
                    className="text-sm text-blue-600 dark:text-blue-400 hover:underline"
                  >
                    {violation.spec_id}
                  </Link>
                </div>
                <p className="text-sm text-gray-700 dark:text-gray-300">
                  {violation.message}
                </p>
                {violation.file && (
                  <p className="mt-1 text-xs text-gray-500 dark:text-gray-400 font-mono">
                    {violation.file}
                    {violation.line && `:${violation.line}`}
                  </p>
                )}
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
