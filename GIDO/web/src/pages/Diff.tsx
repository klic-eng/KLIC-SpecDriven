import { useParams, Link } from 'react-router-dom';
import { GitCommit, Plus, Minus, ArrowLeft, FileText, User, Calendar } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useDiff } from '../hooks/useDiff';
import clsx from 'clsx';

export function Diff() {
  const { id } = useParams<{ id: string }>();
  const { data, isLoading, error } = useDiff(id || '');

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="변경 이력" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="변경 이력" />
        <div className="flex items-center justify-center h-96 text-red-500">
          변경 이력을 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const totalAdditions = data.commits.reduce((sum, c) => sum + c.additions, 0);
  const totalDeletions = data.commits.reduce((sum, c) => sum + c.deletions, 0);

  return (
    <div className="h-full">
      <Header title="변경 이력" />

      <div className="p-6 space-y-6">
        {/* 뒤로가기 & 스펙 정보 */}
        <div className="flex items-center justify-between">
          <Link
            to={`/specs/${id}`}
            className="flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-blue-600 dark:hover:text-blue-400 transition-colors"
          >
            <ArrowLeft className="w-4 h-4" />
            <span>스펙으로 돌아가기</span>
          </Link>
          <div className="flex items-center gap-2 text-gray-600 dark:text-gray-400">
            <FileText className="w-4 h-4" />
            <span className="font-medium">{data.spec_id}</span>
          </div>
        </div>

        {/* 요약 통계 */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="p-4 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">총 커밋 수</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {data.commits.length}
            </p>
          </div>
          <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-xl border border-green-200 dark:border-green-800">
            <p className="text-sm text-green-600 dark:text-green-400">추가된 줄</p>
            <p className="text-2xl font-bold text-green-700 dark:text-green-300 flex items-center gap-1">
              <Plus className="w-5 h-5" />
              {totalAdditions}
            </p>
          </div>
          <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-xl border border-red-200 dark:border-red-800">
            <p className="text-sm text-red-600 dark:text-red-400">삭제된 줄</p>
            <p className="text-2xl font-bold text-red-700 dark:text-red-300 flex items-center gap-1">
              <Minus className="w-5 h-5" />
              {totalDeletions}
            </p>
          </div>
        </div>

        {/* 커밋 히스토리 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="p-4 border-b border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 flex items-center gap-2">
              <GitCommit className="w-5 h-5" />
              커밋 히스토리
            </h3>
          </div>
          <div className="divide-y divide-gray-200 dark:divide-gray-700">
            {data.commits.length === 0 ? (
              <div className="p-8 text-center text-gray-500 dark:text-gray-400">
                커밋 기록이 없습니다
              </div>
            ) : (
              data.commits.map((commit, index) => (
                <div key={commit.hash} className="p-4 hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors">
                  <div className="flex items-start gap-4">
                    {/* 타임라인 마커 */}
                    <div className="flex flex-col items-center">
                      <div className={clsx(
                        'w-10 h-10 rounded-full flex items-center justify-center',
                        index === 0
                          ? 'bg-blue-500 text-white'
                          : 'bg-gray-200 dark:bg-gray-700 text-gray-600 dark:text-gray-400'
                      )}>
                        <GitCommit className="w-5 h-5" />
                      </div>
                      {index < data.commits.length - 1 && (
                        <div className="w-0.5 h-full bg-gray-300 dark:bg-gray-600 mt-2" />
                      )}
                    </div>

                    {/* 커밋 정보 */}
                    <div className="flex-1">
                      <div className="flex items-start justify-between">
                        <div>
                          <p className="font-medium text-gray-900 dark:text-gray-100">
                            {commit.message}
                          </p>
                          <div className="flex items-center gap-4 mt-2 text-sm text-gray-500 dark:text-gray-400">
                            <span className="flex items-center gap-1">
                              <User className="w-4 h-4" />
                              {commit.author}
                            </span>
                            <span className="flex items-center gap-1">
                              <Calendar className="w-4 h-4" />
                              {commit.date}
                            </span>
                            <span className="font-mono text-xs bg-gray-100 dark:bg-gray-700 px-2 py-0.5 rounded">
                              {commit.hash.slice(0, 7)}
                            </span>
                          </div>
                        </div>
                        <div className="flex items-center gap-3 text-sm">
                          <span className="flex items-center gap-1 text-green-600 dark:text-green-400">
                            <Plus className="w-4 h-4" />
                            {commit.additions}
                          </span>
                          <span className="flex items-center gap-1 text-red-600 dark:text-red-400">
                            <Minus className="w-4 h-4" />
                            {commit.deletions}
                          </span>
                        </div>
                      </div>

                      {/* 변경 시각화 바 */}
                      <div className="mt-3 flex items-center gap-1">
                        {Array(Math.min(commit.additions, 20)).fill(0).map((_, i) => (
                          <div key={`add-${i}`} className="w-2 h-2 bg-green-500 rounded-sm" />
                        ))}
                        {commit.additions > 20 && (
                          <span className="text-xs text-green-600">+{commit.additions - 20}</span>
                        )}
                        {Array(Math.min(commit.deletions, 20)).fill(0).map((_, i) => (
                          <div key={`del-${i}`} className="w-2 h-2 bg-red-500 rounded-sm" />
                        ))}
                        {commit.deletions > 20 && (
                          <span className="text-xs text-red-600">+{commit.deletions - 20}</span>
                        )}
                      </div>
                    </div>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
