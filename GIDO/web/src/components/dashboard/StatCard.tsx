import clsx from 'clsx';
import type { ReactNode } from 'react';

type Status = 'default' | 'success' | 'warning' | 'error';

interface StatCardProps {
  title: string;
  value: string | number;
  icon?: ReactNode;
  status?: Status;
  subtitle?: string;
}

const statusStyles: Record<Status, string> = {
  default: 'border-gray-200 dark:border-gray-700',
  success: 'border-green-500 bg-green-50 dark:bg-green-900/20',
  warning: 'border-yellow-500 bg-yellow-50 dark:bg-yellow-900/20',
  error: 'border-red-500 bg-red-50 dark:bg-red-900/20',
};

const valueStyles: Record<Status, string> = {
  default: 'text-gray-900 dark:text-gray-100',
  success: 'text-green-600 dark:text-green-400',
  warning: 'text-yellow-600 dark:text-yellow-400',
  error: 'text-red-600 dark:text-red-400',
};

export function StatCard({ title, value, icon, status = 'default', subtitle }: StatCardProps) {
  return (
    <div
      className={clsx(
        'p-6 rounded-xl border-2 bg-white dark:bg-gray-800 transition-colors',
        statusStyles[status]
      )}
    >
      <div className="flex items-center justify-between mb-2">
        <span className="text-sm font-medium text-gray-500 dark:text-gray-400">
          {title}
        </span>
        {icon && (
          <span className="text-gray-400 dark:text-gray-500">
            {icon}
          </span>
        )}
      </div>

      <div className={clsx('text-3xl font-bold', valueStyles[status])}>
        {value}
      </div>

      {subtitle && (
        <p className="mt-1 text-sm text-gray-500 dark:text-gray-400">
          {subtitle}
        </p>
      )}
    </div>
  );
}
