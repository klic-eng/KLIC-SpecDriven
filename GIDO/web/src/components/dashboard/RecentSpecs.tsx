import { Link } from 'react-router-dom';
import { FileText, Clock } from 'lucide-react';
import type { SpecSummary } from '../../types/spec';
import { TierBadge } from '../specs/TierBadge';

interface RecentSpecsProps {
  specs: SpecSummary[];
}

export function RecentSpecs({ specs }: RecentSpecsProps) {
  return (
    <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
        <Clock className="w-5 h-5" />
        최근 스펙
      </h3>

      <div className="space-y-3">
        {specs.length === 0 ? (
          <p className="text-gray-500 dark:text-gray-400 text-sm">
            스펙이 없습니다
          </p>
        ) : (
          specs.map((spec) => (
            <Link
              key={spec.id}
              to={`/specs/${spec.id}`}
              className="flex items-center gap-3 p-3 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors"
            >
              <FileText className="w-5 h-5 text-gray-400" />
              <div className="flex-1 min-w-0">
                <p className="font-medium text-gray-900 dark:text-gray-100 truncate">
                  {spec.title}
                </p>
                <p className="text-sm text-gray-500 dark:text-gray-400">
                  {spec.id}
                </p>
              </div>
              <TierBadge tier={spec.tier} />
              <span className="text-xs text-gray-400">
                {spec.updated_at}
              </span>
            </Link>
          ))
        )}
      </div>
    </div>
  );
}
