import { useState } from 'react';
import { Link } from 'react-router-dom';
import { CheckCircle, XCircle } from 'lucide-react';
import clsx from 'clsx';
import type { SyncItem } from '../../types/sync';

interface RequirementStatusProps {
  implemented: SyncItem[];
  missing: SyncItem[];
}

type Tab = 'implemented' | 'missing';

export function RequirementStatus({ implemented, missing }: RequirementStatusProps) {
  const [activeTab, setActiveTab] = useState<Tab>('missing');

  const items = activeTab === 'implemented' ? implemented : missing;

  return (
    <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
      {/* 탭 */}
      <div className="flex gap-2 mb-4">
        <button
          onClick={() => setActiveTab('missing')}
          className={clsx(
            'px-4 py-2 rounded-lg font-medium transition-colors',
            activeTab === 'missing'
              ? 'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400'
              : 'text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-700'
          )}
        >
          <XCircle className="w-4 h-4 inline mr-2" />
          미구현 ({missing.length})
        </button>
        <button
          onClick={() => setActiveTab('implemented')}
          className={clsx(
            'px-4 py-2 rounded-lg font-medium transition-colors',
            activeTab === 'implemented'
              ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-400'
              : 'text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-700'
          )}
        >
          <CheckCircle className="w-4 h-4 inline mr-2" />
          구현됨 ({implemented.length})
        </button>
      </div>

      {/* 목록 */}
      <div className="max-h-96 overflow-y-auto space-y-2">
        {items.length === 0 ? (
          <p className="text-center py-4 text-gray-500 dark:text-gray-400">
            항목이 없습니다
          </p>
        ) : (
          items.map((item) => (
            <div
              key={item.requirement_id}
              className={clsx(
                'p-3 rounded-lg border',
                activeTab === 'implemented'
                  ? 'bg-green-50 dark:bg-green-900/10 border-green-200 dark:border-green-800'
                  : 'bg-red-50 dark:bg-red-900/10 border-red-200 dark:border-red-800'
              )}
            >
              <div className="flex items-center justify-between">
                <span className="font-mono text-sm font-medium text-gray-900 dark:text-gray-100">
                  {item.requirement_id}
                </span>
                <Link
                  to={`/specs/${item.spec_id}`}
                  className="text-sm text-blue-600 dark:text-blue-400 hover:underline"
                >
                  {item.spec_id}
                </Link>
              </div>
              {item.locations && item.locations.length > 0 && (
                <div className="mt-1 text-xs text-gray-500 dark:text-gray-400 font-mono">
                  {item.locations.slice(0, 3).map((loc, i) => (
                    <div key={i}>{loc}</div>
                  ))}
                  {item.locations.length > 3 && (
                    <div>+{item.locations.length - 3}개 더</div>
                  )}
                </div>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
