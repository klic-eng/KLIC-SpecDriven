import clsx from 'clsx';
import type { SyncStatus } from '../../types/sync';

interface SyncProgressProps {
  status: SyncStatus;
}

export function SyncProgress({ status }: SyncProgressProps) {
  const { rate, implemented, missing } = status;

  // 색상 결정
  const getBarColor = () => {
    if (rate >= 90) return 'bg-green-500';
    if (rate >= 70) return 'bg-blue-500';
    if (rate >= 50) return 'bg-yellow-500';
    return 'bg-red-500';
  };

  return (
    <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        동기화율
      </h3>

      {/* 프로그레스 바 */}
      <div className="mb-4">
        <div className="flex justify-between text-sm mb-2">
          <span className="text-gray-600 dark:text-gray-400">진행률</span>
          <span className="font-semibold text-gray-900 dark:text-gray-100">
            {rate.toFixed(1)}%
          </span>
        </div>
        <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
          <div
            className={clsx('h-full transition-all duration-500 rounded-full', getBarColor())}
            style={{ width: `${rate}%` }}
          />
        </div>
      </div>

      {/* 통계 */}
      <div className="grid grid-cols-2 gap-4">
        <div className="p-3 bg-green-50 dark:bg-green-900/20 rounded-lg">
          <p className="text-sm text-green-600 dark:text-green-400">구현됨</p>
          <p className="text-2xl font-bold text-green-700 dark:text-green-300">
            {implemented}
          </p>
        </div>
        <div className="p-3 bg-red-50 dark:bg-red-900/20 rounded-lg">
          <p className="text-sm text-red-600 dark:text-red-400">미구현</p>
          <p className="text-2xl font-bold text-red-700 dark:text-red-300">
            {missing}
          </p>
        </div>
      </div>
    </div>
  );
}
