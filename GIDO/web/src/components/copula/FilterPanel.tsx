// Copula Filter Panel

import { useCopulaStore } from '../../stores/copulaStore';
import { typeColors } from './layout';

const ALL_TYPES = ['Spec', 'Decision', 'Experiment', 'Pattern', 'Rule', 'Bug', 'Metric', 'Concept', 'Code'];

export function FilterPanel() {
  const { filters, toggleNodeType, nodes } = useCopulaStore();

  // Count nodes by type
  const counts: Record<string, number> = {};
  for (const n of nodes) counts[n.node_type] = (counts[n.node_type] || 0) + 1;

  return (
    <div className="absolute top-4 left-4 z-10 bg-white dark:bg-gray-800 rounded-lg shadow-lg p-4 w-56 max-h-[80vh] overflow-y-auto">
      <h3 className="text-sm font-semibold text-gray-700 dark:text-gray-300 mb-2">노드 타입</h3>
      {ALL_TYPES.map(type => (
        <label key={type} className="flex items-center gap-2 py-1 cursor-pointer">
          <input
            type="checkbox"
            checked={filters.nodeTypes.has(type)}
            onChange={() => toggleNodeType(type)}
            className="rounded"
          />
          <span
            className="w-2.5 h-2.5 rounded-full"
            style={{ backgroundColor: typeColors[type] || '#6b7280' }}
          />
          <span className="text-xs text-gray-600 dark:text-gray-400 flex-1">{type}</span>
          <span className="text-[10px] text-gray-400">{counts[type] || 0}</span>
        </label>
      ))}

    </div>
  );
}
