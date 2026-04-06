import { Link } from 'react-router-dom';
import { Trash2, Shield } from 'lucide-react';
import clsx from 'clsx';
import type { SpecSummary } from '../../types/spec';
import { TierBadge } from './TierBadge';
import { StatusBadge } from './StatusBadge';

// 품질 점수 색상
const getQualityColor = (score: number) => {
  if (score >= 85) return 'text-green-700 dark:text-green-300 bg-green-100 dark:bg-green-900/30';
  if (score >= 70) return 'text-blue-700 dark:text-blue-300 bg-blue-100 dark:bg-blue-900/30';
  if (score >= 50) return 'text-yellow-700 dark:text-yellow-300 bg-yellow-100 dark:bg-yellow-900/30';
  return 'text-red-700 dark:text-red-300 bg-red-100 dark:bg-red-900/30';
};

interface SpecTableProps {
  specs: SpecSummary[];
  onDelete?: (id: string, title: string) => void;
}

export function SpecTable({ specs, onDelete }: SpecTableProps) {
  if (specs.length === 0) {
    return (
      <div className="text-center py-12 text-gray-500 dark:text-gray-400">
        스펙이 없습니다
      </div>
    );
  }

  return (
    <div className="overflow-x-auto">
      <table className="w-full">
        <thead>
          <tr className="border-b border-gray-200 dark:border-gray-700">
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              ID
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              제목
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              티어
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              상태
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              요구사항
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              <div className="flex items-center gap-1">
                <Shield className="w-4 h-4" />
                품질
              </div>
            </th>
            <th className="text-left py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
              수정일
            </th>
            {onDelete && (
              <th className="text-right py-3 px-4 font-semibold text-gray-600 dark:text-gray-300">
                작업
              </th>
            )}
          </tr>
        </thead>
        <tbody>
          {specs.map((spec) => (
            <tr
              key={spec.id}
              className="border-b border-gray-100 dark:border-gray-800 hover:bg-gray-50 dark:hover:bg-gray-800/50 transition-colors"
            >
              <td className="py-3 px-4">
                <Link
                  to={`/specs/${spec.id}`}
                  className="font-mono text-sm text-blue-600 dark:text-blue-400 hover:underline"
                >
                  {spec.id}
                </Link>
              </td>
              <td className="py-3 px-4">
                <Link
                  to={`/specs/${spec.id}`}
                  className="font-medium text-gray-900 dark:text-gray-100 hover:text-blue-600 dark:hover:text-blue-400"
                >
                  {spec.title}
                </Link>
              </td>
              <td className="py-3 px-4">
                <TierBadge tier={spec.tier} size="sm" />
              </td>
              <td className="py-3 px-4">
                <StatusBadge status={spec.status} />
              </td>
              <td className="py-3 px-4">
                <span className="text-sm text-gray-600 dark:text-gray-400">
                  {spec.requirements.total}
                </span>
              </td>
              <td className="py-3 px-4">
                <span className={clsx(
                  'inline-flex items-center px-2 py-0.5 rounded text-xs font-semibold',
                  getQualityColor(spec.quality_score ?? 0)
                )}>
                  {(spec.quality_score ?? 0).toFixed(0)}점
                </span>
              </td>
              <td className="py-3 px-4">
                <span className="text-sm text-gray-500 dark:text-gray-400">
                  {spec.updated_at}
                </span>
              </td>
              {onDelete && (
                <td className="py-3 px-4 text-right">
                  <button aria-label="스펙 삭제"
                    onClick={(e) => {
                      e.preventDefault();
                      onDelete(spec.id, spec.title);
                    }}
                    className="p-2 text-gray-400 hover:text-red-500 hover:bg-red-50 dark:hover:bg-red-900/20 rounded-lg transition-colors"
                    title="스펙 삭제"
                  >
                    <Trash2 className="w-4 h-4" />
                  </button>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
