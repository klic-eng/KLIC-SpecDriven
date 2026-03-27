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
    className: ' dark:/30  dark:',
  },
  approved: {
    label: 'Approved',
    className: ' dark:/30  dark:',
  },
  implemented: {
    label: 'Implemented',
    className: ' dark:/30  dark:',
  },
  in_progress: {
    label: 'In Progress',
    className: ' dark:/30  dark:',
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
