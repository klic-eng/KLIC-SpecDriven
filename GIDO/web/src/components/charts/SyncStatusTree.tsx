import { cn } from '@/lib/utils';

interface SyncNode {
  id: string;
  label: string;
  status: 'synced' | 'pending' | 'error';
  children?: SyncNode[];
}

interface SyncStatusTreeProps {
  items: SyncNode[];
  title?: string;
}

const STATUS_COLORS: Record<SyncNode['status'], string> = {
  synced: 'var(--status-success)',
  pending: 'var(--status-warning)',
  error: 'var(--status-danger)',
};

const STATUS_LABELS: Record<SyncNode['status'], string> = {
  synced: 'Synced',
  pending: 'Pending',
  error: 'Error',
};

export function SyncStatusTree({ items, title }: SyncStatusTreeProps) {
  return (
    <div
      data-testid="sync-status-tree"
      className="rounded-lg border p-4"
      style={{
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-default)',
      }}
    >
      {title && (
        <h3
          className="text-sm font-semibold mb-3"
          style={{ color: 'var(--text-primary)' }}
        >
          {title}
        </h3>
      )}
      <div className="space-y-1">
        {items.map((item) => (
          <SyncNodeComponent key={item.id} node={item} depth={0} />
        ))}
      </div>
    </div>
  );
}

function SyncNodeComponent({ node, depth }: { node: SyncNode; depth: number }) {
  return (
    <div style={{ paddingLeft: depth * 16 }}>
      <div
        className={cn(
          'flex items-center gap-2 py-1.5 px-2 rounded text-sm',
          depth === 0 && 'font-medium',
        )}
        style={{ color: 'var(--text-secondary)' }}
      >
        <span
          data-sync-status={node.status}
          className="w-2 h-2 rounded-full flex-shrink-0"
          style={{ backgroundColor: STATUS_COLORS[node.status] }}
          title={STATUS_LABELS[node.status]}
        />
        <span>{node.label}</span>
        <span
          className="text-xs ml-auto"
          style={{ color: STATUS_COLORS[node.status] }}
        >
          {STATUS_LABELS[node.status]}
        </span>
      </div>
      {node.children?.map((child) => (
        <SyncNodeComponent key={child.id} node={child} depth={depth + 1} />
      ))}
    </div>
  );
}

export type { SyncNode };
