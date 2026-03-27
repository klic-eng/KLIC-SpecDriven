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
    className: ' dark:',
    bgClass: ' dark:/30  dark:',
  },
  critical: {
    icon: XCircle,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  high: {
    icon: AlertCircle,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  error: {
    icon: AlertCircle,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  medium: {
    icon: AlertTriangle,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  warning: {
    icon: AlertTriangle,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  low: {
    icon: Info,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
  info: {
    icon: Info,
    className: ' dark:',
    bgClass: ' dark:/20  dark:',
  },
};

export function ViolationList({ violations }: ViolationListProps) {
  if (violations.length === 0) {
    return (
      <div className="text-center py-8  dark:">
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
              'p-4  border',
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
                    className="text-sm  dark: hover:underline"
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
