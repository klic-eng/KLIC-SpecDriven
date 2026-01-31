import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Code, FileCode, TestTube, CheckCircle, XCircle, AlertCircle, Sparkles, Plus } from 'lucide-react';
import clsx from 'clsx';
import { Header } from '../components/layout/Header';
import { useAmen } from '../hooks/useAmen';
import { useSpecs } from '../hooks/useSpecs';
import { AmenExecuteModal } from '../components/amen/AmenExecuteModal';
import type { AmenGeneration, GeneratedFile } from '../types/amen';

function StatusIcon({ status }: { status: AmenGeneration['status'] }) {
  switch (status) {
    case 'success':
      return <CheckCircle className="w-5 h-5 text-green-500" />;
    case 'partial':
      return <AlertCircle className="w-5 h-5 text-yellow-500" />;
    case 'failed':
      return <XCircle className="w-5 h-5 text-red-500" />;
  }
}

function FileTypeIcon({ type }: { type: GeneratedFile['type'] }) {
  switch (type) {
    case 'source':
      return <FileCode className="w-4 h-4 text-blue-500" />;
    case 'test':
      return <TestTube className="w-4 h-4 text-green-500" />;
    case 'config':
      return <Code className="w-4 h-4 text-purple-500" />;
  }
}

export function Amen() {
  const { data: amen, isLoading, error } = useAmen();
  const { data: specsData } = useSpecs();
  const [isExecuteOpen, setIsExecuteOpen] = useState(false);

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="코드 생성" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !amen) {
    return (
      <div className="h-full">
        <Header title="코드 생성" />
        <div className="flex items-center justify-center h-96 text-red-500">
          데이터를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const successCount = amen.generations.filter(g => g.status === 'success').length;
  const totalTests = amen.generations.reduce((sum, g) => sum + g.tests_generated, 0);
  const passedTests = amen.generations.reduce((sum, g) => sum + g.tests_passed, 0);

  return (
    <div className="h-full">
      <Header title="코드 생성" />

      <div className="p-6 space-y-6">
        {/* 새 생성 버튼 */}
        <button
          onClick={() => setIsExecuteOpen(true)}
          className="w-full py-4 border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-xl text-gray-500 dark:text-gray-400 hover:border-yellow-500 hover:text-yellow-500 dark:hover:border-yellow-400 dark:hover:text-yellow-400 transition-colors flex items-center justify-center gap-2"
        >
          <Plus className="w-5 h-5" />
          새 코드 생성
        </button>

        {/* 요약 카드 */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="flex items-center gap-2 text-gray-500 dark:text-gray-400 mb-2">
              <Sparkles className="w-5 h-5" />
              <span className="text-sm">총 생성 횟수</span>
            </div>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {amen.total_generations}
            </p>
          </div>
          <div className="bg-green-50 dark:bg-green-900/20 rounded-xl border border-green-200 dark:border-green-800 p-4">
            <div className="flex items-center gap-2 text-green-600 dark:text-green-400 mb-2">
              <CheckCircle className="w-5 h-5" />
              <span className="text-sm">성공</span>
            </div>
            <p className="text-2xl font-bold text-green-700 dark:text-green-400">
              {successCount}
            </p>
          </div>
          <div className="bg-blue-50 dark:bg-blue-900/20 rounded-xl border border-blue-200 dark:border-blue-800 p-4">
            <div className="flex items-center gap-2 text-blue-600 dark:text-blue-400 mb-2">
              <FileCode className="w-5 h-5" />
              <span className="text-sm">생성 파일</span>
            </div>
            <p className="text-2xl font-bold text-blue-700 dark:text-blue-400">
              {amen.total_files_generated}
            </p>
          </div>
          <div className="bg-purple-50 dark:bg-purple-900/20 rounded-xl border border-purple-200 dark:border-purple-800 p-4">
            <div className="flex items-center gap-2 text-purple-600 dark:text-purple-400 mb-2">
              <TestTube className="w-5 h-5" />
              <span className="text-sm">테스트 통과</span>
            </div>
            <p className="text-2xl font-bold text-purple-700 dark:text-purple-400">
              {passedTests}/{totalTests}
            </p>
          </div>
        </div>

        {/* 생성 이력 목록 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
            <Code className="w-5 h-5" />
            코드 생성 이력
          </h3>
          <div className="space-y-4">
            {amen.generations.map((gen) => (
              <div
                key={gen.id}
                className={clsx(
                  'p-4 rounded-lg border',
                  gen.status === 'success' && 'bg-green-50 dark:bg-green-900/10 border-green-200 dark:border-green-800',
                  gen.status === 'partial' && 'bg-yellow-50 dark:bg-yellow-900/10 border-yellow-200 dark:border-yellow-800',
                  gen.status === 'failed' && 'bg-red-50 dark:bg-red-900/10 border-red-200 dark:border-red-800'
                )}
              >
                <div className="flex items-start justify-between mb-3">
                  <div className="flex items-start gap-3">
                    <StatusIcon status={gen.status} />
                    <div>
                      <Link
                        to={`/specs/${gen.spec_id}`}
                        className="font-medium text-gray-900 dark:text-gray-100 hover:text-blue-500 dark:hover:text-blue-400"
                      >
                        {gen.spec_title}
                      </Link>
                      <p className="text-sm text-gray-500 dark:text-gray-400">
                        {gen.created_at} · {gen.files_generated.length}개 파일 생성
                      </p>
                    </div>
                  </div>
                  <div className="text-right">
                    <span className={clsx(
                      'text-sm font-medium',
                      gen.tests_passed === gen.tests_generated ? 'text-green-600 dark:text-green-400' :
                      gen.tests_passed > 0 ? 'text-yellow-600 dark:text-yellow-400' :
                      'text-red-600 dark:text-red-400'
                    )}>
                      {gen.tests_passed}/{gen.tests_generated} 테스트 통과
                    </span>
                  </div>
                </div>

                {/* 생성된 파일 목록 */}
                <div className="mt-3 space-y-1">
                  {gen.files_generated.map((file, index) => (
                    <div
                      key={index}
                      className="flex items-center justify-between py-1.5 px-3 bg-white/50 dark:bg-gray-800/50 rounded"
                    >
                      <div className="flex items-center gap-2">
                        <FileTypeIcon type={file.type} />
                        <span className="text-sm font-mono text-gray-700 dark:text-gray-300">
                          {file.path}
                        </span>
                      </div>
                      <span className="text-xs text-gray-500 dark:text-gray-400">
                        {file.lines} 줄
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* TDD 워크플로우 설명 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
            <Sparkles className="w-5 h-5 text-yellow-500" />
            GIDO Amen: 스펙 기반 코드 생성
          </h3>
          <p className="text-gray-600 dark:text-gray-400 mb-4">
            <code className="bg-gray-100 dark:bg-gray-700 px-2 py-1 rounded">gido amen</code> 명령어는
            스펙 문서를 기반으로 TDD 방식의 코드를 자동 생성합니다.
          </p>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
            <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-lg">
              <h4 className="font-medium text-red-700 dark:text-red-400 mb-2">
                1. Red (실패 테스트)
              </h4>
              <p className="text-sm text-red-600 dark:text-red-300">
                요구사항을 검증하는 테스트 코드 먼저 생성
              </p>
            </div>
            <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-lg">
              <h4 className="font-medium text-green-700 dark:text-green-400 mb-2">
                2. Green (구현)
              </h4>
              <p className="text-sm text-green-600 dark:text-green-300">
                테스트를 통과하는 최소 구현 코드 생성
              </p>
            </div>
            <div className="p-4 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
              <h4 className="font-medium text-blue-700 dark:text-blue-400 mb-2">
                3. Refactor (리팩토링)
              </h4>
              <p className="text-sm text-blue-600 dark:text-blue-300">
                테스트 유지하며 코드 품질 개선
              </p>
            </div>
          </div>
        </div>
      </div>

      {/* 실행 모달 */}
      <AmenExecuteModal
        isOpen={isExecuteOpen}
        onClose={() => setIsExecuteOpen(false)}
        specs={specsData?.specs || []}
      />
    </div>
  );
}
