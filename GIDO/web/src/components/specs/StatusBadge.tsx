import clsx from 'clsx';
import type { SpecStatus } from '../../types/spec';

interface StatusBadgeProps {
  status: SpecStatus;
}

const statusConfig: Record<string, { label: string; className: string }> = {
  draft: {
    label: 'Draft',
    className: 'bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-300',
  },
  review: {
    label: 'Review',
    className: 'bg-purple-100 dark:bg-purple-900/30 text-purple-600 dark:text-purple-300',
  },
  approved: {
    label: 'Approved',
    className: 'bg-blue-100 dark:bg-blue-900/30 text-blue-600 dark:text-blue-300',
  },
  implemented: {
    label: 'Implemented',
    className: 'bg-green-100 dark:bg-green-900/30 text-green-600 dark:text-green-300',
  },
  in_progress: {
    label: 'In Progress',
    className: 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-600 dark:text-yellow-300',
  },
};

export function StatusBadge({ status }: StatusBadgeProps) {
  const config = statusConfig[status] ?? {
    label: status,
    className: 'bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-300',
  };

  return (
    <span
      className={clsx(
        'inline-flex items-center px-2 py-0.5 rounded text-xs font-medium',
        config.className
      )}
    >
      {config.label}
    </span>
  );
}
