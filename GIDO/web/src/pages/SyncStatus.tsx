import { Header } from '../components/layout/Header';
import { SyncProgress } from '../components/sync/SyncProgress';
import { RequirementStatus } from '../components/sync/RequirementStatus';
import { useSync } from '../hooks/useSync';

export function SyncStatus() {
  const { data, isLoading, error } = useSync();

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="동기화 현황" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="동기화 현황" />
        <div className="flex items-center justify-center h-96 text-red-500">
          동기화 상태를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  return (
    <div className="h-full">
      <Header title="동기화 현황" />

      <div className="p-6 space-y-6">
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
          {/* 동기화 진행률 */}
          <SyncProgress status={data.status} />

          {/* 요구사항 상태 */}
          <RequirementStatus
            implemented={data.implemented}
            missing={data.missing}
          />
        </div>

        {/* Orphan 코드 (있는 경우) */}
        {data.orphans.length > 0 && (
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
            <h2 className="text-xl font-semibold text-gray-900 dark:text-gray-100 mb-4">
              고아 코드 ({data.orphans.length}개)
            </h2>
            <p className="text-sm text-gray-500 dark:text-gray-400 mb-4">
              존재하지 않는 요구사항을 참조하는 코드
            </p>
            <div className="space-y-2 max-h-64 overflow-y-auto">
              {data.orphans.map((orphan) => (
                <div
                  key={`${orphan.file}:${orphan.line}`}
                  className="p-3 bg-orange-50 dark:bg-orange-900/20 rounded-lg border border-orange-200 dark:border-orange-800"
                >
                  <div className="flex items-center justify-between mb-1">
                    <span className="font-mono text-sm font-medium text-orange-800 dark:text-orange-200">
                      {orphan.id}
                    </span>
                    <span className="text-xs text-orange-600 dark:text-orange-400 font-mono">
                      {orphan.file}:{orphan.line}
                    </span>
                  </div>
                  <p className="text-sm text-orange-700 dark:text-orange-300 font-mono truncate">
                    {orphan.content}
                  </p>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
