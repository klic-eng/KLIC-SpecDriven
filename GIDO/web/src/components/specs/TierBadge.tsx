import clsx from 'clsx';
import type { Tier } from '../../types/spec';

interface TierBadgeProps {
  tier: Tier;
  size?: 'sm' | 'md';
}

const tierConfig: Record<Tier, { label: string; emoji: string; className: string }> = {
  mvp: {
    label: 'MVP',
    emoji: '✅',
    className: 'bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-300 border-green-300 dark:border-green-700',
  },
  core: {
    label: 'Core',
    emoji: '🔵',
    className: 'bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300 border-blue-300 dark:border-blue-700',
  },
  product: {
    label: 'Product',
    emoji: '🟡',
    className: 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-800 dark:text-yellow-300 border-yellow-300 dark:border-yellow-700',
  },
  rfp: {
    label: 'RFP',
    emoji: '🔴',
    className: 'bg-red-100 dark:bg-red-900/30 text-red-800 dark:text-red-300 border-red-300 dark:border-red-700',
  },
};

export function TierBadge({ tier, size = 'md' }: TierBadgeProps) {
  // 대소문자 모두 지원하도록 소문자로 정규화
  const normalizedTier = tier.toLowerCase() as Tier;
  const config = tierConfig[normalizedTier];

  if (!config) {
    return <span className="text-xs text-gray-500">Unknown: {tier}</span>;
  }

  return (
    <span
      className={clsx(
        'inline-flex items-center gap-1 rounded-full border font-medium',
        config.className,
        size === 'sm' ? 'px-2 py-0.5 text-xs' : 'px-2.5 py-1 text-sm'
      )}
    >
      <span>{config.emoji}</span>
      <span>{config.label}</span>
    </span>
  );
}
