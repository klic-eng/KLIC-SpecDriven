import { useParams, Link } from 'react-router-dom';
import { ArrowLeft, FileCode, GitBranch, Plus, Minus, Edit3 } from 'lucide-react';
import clsx from 'clsx';
import { Header } from '../components/layout/Header';
import { useImpact } from '../hooks/useImpact';
import { MermaidDiagram } from '../components/common/MermaidDiagram';
import type { AffectedFile } from '../types/impact';

function ChangeTypeIcon({ type }: { type: AffectedFile['change_type'] }) {
  switch (type) {
    case 'added':
      return <Plus className="w-4 h-4 text-green-500" />;
    case 'modified':
      return <Edit3 className="w-4 h-4 text-yellow-500" />;
    case 'deleted':
      return <Minus className="w-4 h-4 text-red-500" />;
  }
}

export function Impact() {
  const { id, phase } = useParams<{ id: string; phase?: string }>();
  // id와 phase를 결합하여 전체 spec_id 생성
  const fullSpecId = phase ? `${id}/${phase}` : (id || '');
  const { data: impact, isLoading, error } = useImpact(fullSpecId);

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="영향 분석" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !impact) {
    return (
      <div className="h-full">
        <Header title="영향 분석" />
        <div className="flex items-center justify-center h-96 text-red-500">
          영향 분석 데이터를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const totalLinesChanged = impact.affected_files.reduce((sum, f) => sum + f.lines_changed, 0);

  return (
    <div className="h-full">
      <Header title="영향 분석" />

      <div className="p-6 space-y-6">
        {/* 상단 네비게이션 */}
        <div className="flex items-center justify-between">
          <Link
            to={`/specs/${id}`}
            className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
          >
            <ArrowLeft className="w-4 h-4" />
            스펙으로 돌아가기
          </Link>
          <div className="flex items-center gap-2 px-3 py-1.5 bg-gray-100 dark:bg-gray-700 rounded-lg">
            <FileCode className="w-4 h-4 text-gray-500" />
            <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
              {impact.spec_id}
            </span>
          </div>
        </div>

        {/* 요약 카드 */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <p className="text-sm text-gray-500 dark:text-gray-400">영향받는 파일</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {impact.affected_files.length}
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <p className="text-sm text-gray-500 dark:text-gray-400">의존성 관계</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {impact.dependencies.length}
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <p className="text-sm text-gray-500 dark:text-gray-400">변경 라인 수</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {totalLinesChanged}
            </p>
          </div>
        </div>

        {/* 의존성 다이어그램 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
            <GitBranch className="w-5 h-5" />
            의존성 그래프
          </h3>
          <MermaidDiagram chart={impact.mermaid_diagram} />
        </div>

        {/* 영향받는 파일 목록 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
            <FileCode className="w-5 h-5" />
            영향받는 파일
          </h3>
          <div className="space-y-2">
            {impact.affected_files.map((file, index) => (
              <div
                key={index}
                className="flex items-center justify-between p-3 bg-gray-50 dark:bg-gray-700/50 rounded-lg"
              >
                <div className="flex items-center gap-3">
                  <ChangeTypeIcon type={file.change_type} />
                  <span className="text-sm font-mono text-gray-700 dark:text-gray-300">
                    {file.path}
                  </span>
                </div>
                <div className="flex items-center gap-2">
                  <span className={clsx(
                    'text-xs px-2 py-1 rounded-full',
                    file.change_type === 'added' && 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400',
                    file.change_type === 'modified' && 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400',
                    file.change_type === 'deleted' && 'bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400'
                  )}>
                    {file.change_type === 'added' && '추가'}
                    {file.change_type === 'modified' && '수정'}
                    {file.change_type === 'deleted' && '삭제'}
                  </span>
                  <span className="text-xs text-gray-500 dark:text-gray-400">
                    {file.lines_changed} 줄
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* 의존성 테이블 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            의존성 관계
          </h3>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-gray-200 dark:border-gray-700">
                  <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">From</th>
                  <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">관계</th>
                  <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">To</th>
                </tr>
              </thead>
              <tbody>
                {impact.dependencies.map((dep, index) => (
                  <tr key={index} className="border-b border-gray-100 dark:border-gray-700/50">
                    <td className="py-3 px-4 font-mono text-gray-700 dark:text-gray-300">
                      {dep.from}
                    </td>
                    <td className="py-3 px-4">
                      <span className={clsx(
                        'text-xs px-2 py-1 rounded-full',
                        dep.type === 'imports' && 'bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400',
                        dep.type === 'implements' && 'bg-purple-100 text-purple-700 dark:bg-purple-900/30 dark:text-purple-400',
                        dep.type === 'extends' && 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400',
                        dep.type === 'uses' && 'bg-gray-100 text-gray-700 dark:bg-gray-900/30 dark:text-gray-400'
                      )}>
                        {dep.type}
                      </span>
                    </td>
                    <td className="py-3 px-4 font-mono text-gray-700 dark:text-gray-300">
                      {dep.to}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </div>
    </div>
  );
}
