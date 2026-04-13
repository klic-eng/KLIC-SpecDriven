// Copula Knowledge Graph Page

import { useEffect } from 'react';
import { useCopulaStore } from '../stores/copulaStore';
import { GraphifyGraph } from '../components/copula/GraphifyGraph';

export function CopulaPage() {
  const { healthScore, nodes, edges, communities, triggerIndex, isLoading, fetchGraph, error } = useCopulaStore();

  useEffect(() => {
    fetchGraph();
  }, [fetchGraph]);

  return (
    <div className="h-[calc(100vh-4rem)] flex flex-col bg-gray-950">
      {/* Header bar */}
      <div className="flex-shrink-0 bg-gray-900 border-b border-gray-800 px-4 py-2 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <h1 className="text-lg font-bold text-gray-200">지식 그래프</h1>
          <span className="text-xs text-gray-500">
            {nodes.length} nodes · {edges.length} edges · {communities.length} communities
          </span>
        </div>
        <div className="flex items-center gap-3">
          {/* Health score */}
          <div className="flex items-center gap-1.5">
            <span className="text-xs text-gray-500">건강도</span>
            <div className="w-20 h-2 bg-gray-800 rounded-full overflow-hidden">
              <div
                className="h-full rounded-full transition-all"
                style={{
                  width: `${healthScore * 100}%`,
                  backgroundColor: healthScore > 0.7 ? '#22c55e' : healthScore > 0.4 ? '#eab308' : '#ef4444',
                }}
              />
            </div>
            <span className="text-xs font-medium text-gray-400">
              {Math.round(healthScore * 100)}%
            </span>
          </div>
          {/* Index button */}
          <button
            onClick={triggerIndex}
            disabled={isLoading}
            className="px-3 py-1.5 text-xs font-medium bg-blue-600 text-white rounded hover:bg-blue-500 disabled:opacity-50 transition-colors"
          >
            {isLoading ? '인덱싱 중...' : '인덱싱'}
          </button>
        </div>
      </div>

      {/* Error banner */}
      {error && (
        <div className="flex-shrink-0 bg-red-900/40 text-red-300 text-xs px-4 py-1">
          {error}
        </div>
      )}

      {/* Graph */}
      <div className="flex-1 min-h-0">
        <GraphifyGraph nodes={nodes} edges={edges} communities={communities} />
      </div>
    </div>
  );
}
