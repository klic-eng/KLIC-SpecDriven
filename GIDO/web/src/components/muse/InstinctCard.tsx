import type { Instinct } from '../../api/muse';
import { Brain, Zap, UserCheck } from 'lucide-react';

interface InstinctCardProps {
  instinct: Instinct;
}

export function InstinctCard({ instinct }: InstinctCardProps) {
  const confidenceWidth = instinct.confidence * 100;

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-3">
        <div className="flex items-center gap-2">
          <Brain className="w-5 h-5 text-purple-500" />
          <span className="font-mono text-sm text-gray-500 dark:text-gray-400">{instinct.id}</span>
        </div>
        <div className="flex items-center gap-1">
          {instinct.source === 'manual' ? (
            <UserCheck className="w-4 h-4 text-blue-500" />
          ) : (
            <Zap className="w-4 h-4 text-yellow-500" />
          )}
        </div>
      </div>

      <div className="mb-3">
        <p className="text-sm text-gray-500 dark:text-gray-400 mb-1">Trigger</p>
        <p className="text-gray-900 dark:text-gray-100">{instinct.trigger}</p>
      </div>

      <div className="mb-3">
        <p className="text-sm text-gray-500 dark:text-gray-400 mb-1">Action</p>
        <p className="text-gray-900 dark:text-gray-100">{instinct.action}</p>
      </div>

      {instinct.evidence && (
        <div className="mb-3 p-2 bg-gray-50 dark:bg-gray-700 rounded text-sm">
          <p className="text-gray-600 dark:text-gray-400">{instinct.evidence}</p>
        </div>
      )}

      <div className="space-y-2">
        <div className="flex items-center justify-between text-sm">
          <span className="text-gray-500 dark:text-gray-400">Confidence</span>
          <span className="font-medium text-gray-900 dark:text-gray-100">{(instinct.confidence * 100).toFixed(0)}%</span>
        </div>
        <div className="h-2 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
          <div
            className="h-full bg-purple-500 transition-all"
            style={{ width: `${confidenceWidth}%` }}
          />
        </div>
      </div>

      <div className="mt-3 flex items-center justify-between">
        <span className="px-2 py-1 bg-purple-100 dark:bg-purple-900/30 text-purple-700 dark:text-purple-300 rounded text-xs">
          {instinct.domain}
        </span>
        <span className="text-xs text-gray-400">
          {new Date(instinct.created_at).toLocaleDateString()}
        </span>
      </div>
    </div>
  );
}
