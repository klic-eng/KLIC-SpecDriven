import type { ContextItem } from '../../api/muse';
import { FileText, Tag, CheckCircle } from 'lucide-react';

interface ContextItemCardProps {
  item: ContextItem;
}

export function ContextItemCard({ item }: ContextItemCardProps) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2">
          <FileText className="w-4 h-4 text-gray-500" />
          <span className="font-mono text-sm text-gray-500 dark:text-gray-400">{item.id}</span>
        </div>
        <div className="flex items-center gap-2">
          {item.metadata.validated && (
            <CheckCircle className="w-4 h-4 text-green-500" />
          )}
          <span className="px-2 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded text-xs">
            {item.layer}
          </span>
        </div>
      </div>

      <p className="text-gray-900 dark:text-gray-100 mb-3 line-clamp-3">
        {item.content}
      </p>

      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-1 text-gray-500 dark:text-gray-400">
          <span>Confidence:</span>
          <span className="font-medium text-gray-900 dark:text-gray-100">{(item.confidence * 100).toFixed(0)}%</span>
        </div>
        <span className="text-xs text-gray-400">
          {item.metadata.itemType}
        </span>
      </div>

      {item.tags.length > 0 && (
        <div className="mt-2 flex items-center gap-1 flex-wrap">
          <Tag className="w-3 h-3 text-gray-400" />
          {item.tags.slice(0, 3).map((tag) => (
            <span
              key={tag}
              className="px-2 py-0.5 bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 rounded text-xs"
            >
              {tag}
            </span>
          ))}
        </div>
      )}

      <p className="text-xs text-gray-400 mt-2 truncate">
        {item.source}
      </p>
    </div>
  );
}
