import type { Pattern } from '../../api/muse';
import { Lightbulb, TrendingUp } from 'lucide-react';

interface PatternCardProps {
  pattern: Pattern;
}

export function PatternCard({ pattern }: PatternCardProps) {
  const confidenceColor = pattern.confidence >= 0.8
    ? ''
    : pattern.confidence >= 0.6
    ? ''
    : '';

  return (
    <div className="bg-white dark:bg-gray-800  p-4  border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2">
          <Lightbulb className="w-5 h-5 " />
          <span className="font-mono text-sm text-gray-500 dark:text-gray-400">{pattern.id}</span>
        </div>
        <div className="flex items-center gap-2">
          <span className={`px-2 py-1 rounded text-xs text-white ${confidenceColor}`}>
            {(pattern.confidence * 100).toFixed(0)}%
          </span>
        </div>
      </div>

      <p className="text-gray-900 dark:text-gray-100 mb-3">{pattern.pattern}</p>

      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-1 text-gray-500 dark:text-gray-400">
          <TrendingUp className="w-4 h-4" />
          <span>Seen {pattern.count} times</span>
        </div>
        <span className="px-2 py-1  dark:/30  dark: rounded text-xs">
          {pattern.domain}
        </span>
      </div>

      <p className="text-xs text-gray-400 mt-2">
        {new Date(pattern.created_at).toLocaleDateString()}
      </p>
    </div>
  );
}
