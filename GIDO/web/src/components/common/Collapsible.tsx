import { useState, type ReactNode } from 'react';
import { ChevronDown, ChevronRight } from 'lucide-react';
import clsx from 'clsx';

interface CollapsibleProps {
  title: ReactNode;
  children: ReactNode;
  defaultOpen?: boolean;
  badge?: ReactNode;
  className?: string;
  headerClassName?: string;
  contentClassName?: string;
}

export function Collapsible({
  title,
  children,
  defaultOpen = true,
  badge,
  className = '',
  headerClassName = '',
  contentClassName = '',
}: CollapsibleProps) {
  const [isOpen, setIsOpen] = useState(defaultOpen);

  return (
    <div className={clsx('collapsible', className)}>
      <button type="button" aria-label="섹션 접기/펼치기"
        onClick={() => setIsOpen(!isOpen)}
        className={clsx(
          'w-full flex items-center justify-between gap-2 py-2 px-3 ',
          'bg-gray-100 dark:bg-gray-700/50 hover:bg-gray-200 dark:hover:bg-gray-700',
          'transition-colors cursor-pointer select-none',
          headerClassName
        )}
      >
        <div className="flex items-center gap-2 font-medium text-gray-900 dark:text-gray-100">
          {isOpen ? (
            <ChevronDown className="w-4 h-4 text-gray-500" />
          ) : (
            <ChevronRight className="w-4 h-4 text-gray-500" />
          )}
          {title}
        </div>
        {badge && <div className="flex-shrink-0">{badge}</div>}
      </button>

      <div
        className={clsx(
          'overflow-hidden transition-all duration-75',
          isOpen ? 'max-h-[5000px] opacity-100' : 'max-h-0 opacity-0',
          contentClassName
        )}
      >
        <div className="pt-3">
          {children}
        </div>
      </div>
    </div>
  );
}

// 요구사항 테이블용 접기 컴포넌트
interface RequirementsCollapsibleProps {
  title: string;
  count: number;
  tier?: 'mvp' | 'core' | 'product' | 'rfp';
  children: ReactNode;
  defaultOpen?: boolean;
}

const TIER_COLORS = {
  mvp: 'bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-300',
  core: 'bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300',
  product: 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-800 dark:text-yellow-300',
  rfp: 'bg-red-100 dark:bg-red-900/30 text-red-800 dark:text-red-300',
};

export function RequirementsCollapsible({
  title,
  count,
  tier,
  children,
  defaultOpen = false,
}: RequirementsCollapsibleProps) {
  return (
    <Collapsible
      title={title}
      defaultOpen={defaultOpen}
      badge={
        <div className="flex items-center gap-2">
          <span className={clsx(
            'px-2 py-0.5 rounded-full text-xs font-medium',
            tier ? TIER_COLORS[tier] : 'bg-gray-200 dark:bg-gray-600 text-gray-700 dark:text-gray-300'
          )}>
            {count}개
          </span>
        </div>
      }
      className="mb-4"
    >
      {children}
    </Collapsible>
  );
}

// 모듈/섹션용 접기 컴포넌트
interface SectionCollapsibleProps {
  title: string;
  icon?: ReactNode;
  children: ReactNode;
  defaultOpen?: boolean;
  itemCount?: number;
}

export function SectionCollapsible({
  title,
  icon,
  children,
  defaultOpen = true,
  itemCount,
}: SectionCollapsibleProps) {
  return (
    <Collapsible
      title={
        <div className="flex items-center gap-2">
          {icon}
          <span>{title}</span>
        </div>
      }
      defaultOpen={defaultOpen}
      badge={
        itemCount !== undefined && (
          <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-blue-100 text-blue-800 dark:bg-blue-900/30 dark:text-blue-400">
            {itemCount}
          </span>
        )
      }
      className="mb-4"
      headerClassName="text-lg"
    >
      {children}
    </Collapsible>
  );
}
