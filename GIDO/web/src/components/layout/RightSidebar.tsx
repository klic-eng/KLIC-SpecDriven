import type { ReactNode } from 'react';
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

export function RightSidebar({
  sections,
  width = '280px',
  className,
}: RightSidebarProps) {
  return (
    <aside
      data-testid="right-sidebar"
      className={cn(
        'flex-shrink-0 overflow-y-auto border-l p-4 space-y-4',
        className,
      )}
      style={{
        width,
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-default)',
      }}
    >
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
    </aside>
  );
}
