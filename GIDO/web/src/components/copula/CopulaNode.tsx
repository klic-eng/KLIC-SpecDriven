// Copula Graph — custom node

import { Handle, Position, type NodeProps } from '@xyflow/react';
import type { CopulaNode as CopulaNodeType } from '../../api/copula';
import { formatPercent } from '../../lib/number-format';
import { typeColors, tierColors } from './layout';

export function CopulaNode({ data }: NodeProps) {
  const node = data as unknown as CopulaNodeType;
  const color = (node.tier && tierColors[node.tier]) || typeColors[node.node_type] || '#6b7280';

  return (
    <div
      className="px-3 py-2 rounded-lg border-2 bg-white dark:bg-gray-800 shadow-sm min-w-[120px] max-w-[200px]"
      style={{ borderColor: color }}
    >
      <Handle type="target" position={Position.Top} className="!bg-gray-400 !w-2 !h-2" />
      <div className="flex items-center gap-1.5 mb-1">
        <span
          className="w-2.5 h-2.5 rounded-full shrink-0"
          style={{ backgroundColor: color }}
        />
        <span className="text-[10px] text-gray-400 uppercase font-medium truncate">
          {node.node_type}
        </span>
        {node.tier && (
          <span
            className="text-[9px] px-1 py-0.5 rounded text-white font-bold ml-auto"
            style={{ backgroundColor: tierColors[node.tier] }}
          >
            {node.tier.toUpperCase()}
          </span>
        )}
      </div>
      <div className="text-xs font-medium text-gray-800 dark:text-gray-200 truncate" title={node.label}>
        {node.label}
      </div>
      <div className="mt-1 flex items-center gap-1">
        <div className="flex-1 h-1 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
          <div
            className="h-full rounded-full"
            style={{ width: `${node.confidence_score * 100}%`, backgroundColor: color }}
          />
        </div>
        <span className="text-[9px] text-gray-400">{formatPercent(node.confidence_score * 100)}</span>
      </div>
      <Handle type="source" position={Position.Bottom} className="!bg-gray-400 !w-2 !h-2" />
    </div>
  );
}
