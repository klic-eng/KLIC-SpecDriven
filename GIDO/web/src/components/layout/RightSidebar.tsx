import type { CSSProperties, ReactNode } from 'react';
import { useState } from 'react';
import {
  ChevronLeft,
  ChevronRight,
  PARENT_HOVER_ATTR,
  type OnLeave,
  type ReducedMotion,
  type Trigger,
} from 'lucide-react-motion';
import { cn } from '@/lib/utils';

interface RightSidebarSection {
  title: string;
  content: ReactNode;
}

interface RightSidebarProps {
  sections: RightSidebarSection[];
  width?: string;
  className?: string;
}

interface SidebarMotionIconProps {
  className?: string;
  style?: CSSProperties;
  'aria-hidden'?: boolean | 'true' | 'false';
  absoluteStrokeWidth?: boolean;
  duration?: number;
  mode?: 'draw' | 'signature';
  onLeave?: OnLeave;
  reducedMotion?: ReducedMotion;
  stagger?: number;
  trigger?: Trigger;
}

const motionIconGroupProps = {
  [PARENT_HOVER_ATTR]: '',
};

const SIDEBAR_CHROME_ICON_COLOR = '#a7f3d0';

const SIDEBAR_ICON_MOTION = {
  absoluteStrokeWidth: true,
  duration: 0.34,
  mode: 'signature',
  onLeave: 'redraw',
  reducedMotion: 'system',
  stagger: 0.045,
  trigger: 'parent-hover',
} satisfies Pick<
  SidebarMotionIconProps,
  | 'absoluteStrokeWidth'
  | 'duration'
  | 'mode'
  | 'onLeave'
  | 'reducedMotion'
  | 'stagger'
  | 'trigger'
>;

export function RightSidebar({
  sections,
  width = '280px',
  className,
}: RightSidebarProps) {
  const [expanded, setExpanded] = useState(false);

  return (
    <aside
      data-testid="right-sidebar"
      data-state={expanded ? 'expanded' : 'collapsed'}
      className={cn(
        'group relative flex-shrink-0 border-l transition-[width] duration-200',
        expanded ? 'overflow-y-auto p-4 space-y-4' : 'overflow-visible p-0',
        className,
      )}
      style={{
        width: expanded ? width : '1px',
        backgroundColor: expanded ? 'var(--bg-surface)' : 'transparent',
        borderColor: 'var(--border-default)',
      }}
    >
      {expanded ? (
        <>
          <button
            type="button"
            aria-label="상세정보 숨기기"
            title="상세정보 숨기기"
            data-testid="right-sidebar-collapse"
            onClick={() => setExpanded(false)}
            className="absolute left-0 top-1/2 z-10 flex h-9 w-9 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full border opacity-0 shadow-sm transition-opacity group-hover:opacity-100 focus:opacity-100"
            style={{
              backgroundColor: 'var(--bg-elevated)',
              borderColor: 'var(--border-default)',
              color: 'var(--text-primary)',
            }}
            {...motionIconGroupProps}
          >
            <ChevronRight
              aria-hidden="true"
              className="h-4 w-4"
              style={sidebarIconStyle(false)}
              {...SIDEBAR_ICON_MOTION}
            />
          </button>
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-sm font-semibold" style={{ color: 'var(--text-primary)' }}>
              상세정보
            </h3>
          </div>
          {sections.map((section) => (
            <div key={section.title}>
              <h4
                className="text-xs font-semibold mb-2 uppercase tracking-wide"
                style={{ color: 'var(--text-muted)' }}
              >
                {section.title}
              </h4>
              <div style={{ color: 'var(--text-secondary)' }}>
                {section.content}
              </div>
            </div>
          ))}
        </>
      ) : (
        <div
          data-testid="right-sidebar-hover-zone"
          className="sticky top-0 flex h-full min-h-40 items-center justify-center"
        >
          <button
            type="button"
            aria-label="상세정보 펼치기"
            title="상세정보 펼치기"
            data-testid="right-sidebar-expand"
            onClick={() => setExpanded(true)}
            className="flex h-9 w-9 translate-x-[-1.125rem] items-center justify-center rounded-full border opacity-0 shadow-sm transition-opacity group-hover:opacity-100 focus:opacity-100"
            style={{
              backgroundColor: 'var(--bg-elevated)',
              borderColor: 'var(--border-default)',
              color: 'var(--text-primary)',
            }}
            {...motionIconGroupProps}
          >
            <ChevronLeft
              aria-hidden="true"
              className="h-4 w-4"
              style={sidebarIconStyle(false)}
              {...SIDEBAR_ICON_MOTION}
            />
          </button>
        </div>
      )}
    </aside>
  );
}

function sidebarIconStyle(isActive: boolean): CSSProperties {
  const base = isActive ? 'var(--sidebar-fg-active)' : 'var(--text-primary)';
  const strength = isActive ? '72%' : '46%';
  return {
    color: `color-mix(in srgb, ${SIDEBAR_CHROME_ICON_COLOR} ${strength}, ${base})`,
  };
}
