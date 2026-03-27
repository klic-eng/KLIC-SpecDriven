import clsx from 'clsx';
import type { Tier } from '../../types/spec';

interface TierBadgeProps {
  tier: Tier;
  size?: 'sm' | 'md';
}

const tierConfig: Record<Tier, { label: string; emoji: string; className: string }> = {
  mvp: {
    label: 'MVP',
    emoji: '🟢',
    className: ' dark:/30  dark:  dark:',
  },
  core: {
    label: 'Core',
    emoji: '🔵',
    className: ' dark:/30  dark:  dark:',
  },
  product: {
    label: 'Product',
    emoji: '🟡',
    className: ' dark:/30  dark:  dark:',
  },
  rfp: {
    label: 'RFP',
    emoji: '🔴',
    className: ' dark:/30  dark:  dark:',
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
        'inline-flex items-center gap-1  border font-medium',
        config.className,
        size === 'sm' ? 'px-2 py-0.5 text-xs' : 'px-2.5 py-1 text-sm'
      )}
    >
      <span>{config.emoji}</span>
      <span>{config.label}</span>
    </span>
  );
}
