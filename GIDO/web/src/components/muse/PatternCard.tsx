import type { Pattern } from '../../api/muse';
import { Lightbulb, TrendingUp } from 'lucide-react';
import { formatPercent } from '../../lib/number-format';

interface PatternCardProps {
  pattern: Pattern;
}

export function PatternCard({ pattern }: PatternCardProps) {
  const confidenceColor = pattern.confidence >= 0.8
    ? 'bg-green-500'
    : pattern.confidence >= 0.6
    ? 'bg-yellow-500'
    : 'bg-red-500';

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2">
          <Lightbulb className="w-5 h-5 text-yellow-500" />
          <span className="font-mono text-sm text-gray-500 dark:text-gray-400">{pattern.id}</span>
        </div>
        <div className="flex items-center gap-2">
          <span className={`px-2 py-1 rounded text-xs text-white ${confidenceColor}`}>
            {formatPercent(pattern.confidence * 100)}
          </span>
        </div>
      </div>

      <p className="text-gray-900 dark:text-gray-100 mb-3">{pattern.pattern}</p>

      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-1 text-gray-500 dark:text-gray-400">
          <TrendingUp className="w-4 h-4" />
          <span>Seen {pattern.count} times</span>
        </div>
        <span className="px-2 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded text-xs">
          {pattern.domain}
        </span>
      </div>

      <p className="text-xs text-gray-400 mt-2">
        {new Date(pattern.created_at).toLocaleDateString()}
      </p>
    </div>
  );
}
