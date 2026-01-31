import { Link } from 'react-router-dom';
import { Network, ArrowRight } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useSpecs } from '../hooks/useSpecs';

export function ImpactList() {
  const { data: specsData, isLoading, error } = useSpecs();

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

  if (error || !specsData) {
    return (
      <div className="h-full">
        <Header title="영향 분석" />
        <div className="flex items-center justify-center h-96 text-red-500">
          스펙 목록을 불러올 수 없습니다
        </div>
      </div>
    );
  }

  return (
    <div className="h-full">
      <Header title="영향 분석" />

      <div className="p-6 space-y-6">
        {/* 설명 */}
        <div className="bg-blue-50 dark:bg-blue-900/20 rounded-xl p-4 border border-blue-200 dark:border-blue-800">
          <div className="flex items-start gap-3">
            <Network className="w-5 h-5 text-blue-500 mt-0.5" />
            <div>
              <h3 className="font-medium text-blue-900 dark:text-blue-100">영향 분석이란?</h3>
              <p className="text-sm text-blue-700 dark:text-blue-300 mt-1">
                스펙 변경 시 영향받는 파일과 의존성 관계를 Mermaid 다이어그램으로 시각화합니다.
              </p>
            </div>
          </div>
        </div>

        {/* 스펙 목록 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="p-4 border-b border-gray-200 dark:border-gray-700">
            <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              스펙별 영향 분석
            </h2>
            <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
              스펙을 선택하여 영향 분석 결과를 확인하세요
            </p>
          </div>

          <div className="divide-y divide-gray-100 dark:divide-gray-700">
            {specsData.specs.map((spec) => (
              <Link
                key={spec.id}
                to={`/impact/${spec.id}`}
                className="flex items-center justify-between p-4 hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors"
              >
                <div className="flex items-center gap-3">
                  <div className="w-10 h-10 rounded-lg bg-purple-100 dark:bg-purple-900/30 flex items-center justify-center">
                    <Network className="w-5 h-5 text-purple-600 dark:text-purple-400" />
                  </div>
                  <div>
                    <h3 className="font-medium text-gray-900 dark:text-gray-100">
                      {spec.title}
                    </h3>
                    <p className="text-sm text-gray-500 dark:text-gray-400">
                      {spec.id} • {spec.requirements.total}개 요구사항
                    </p>
                  </div>
                </div>
                <ArrowRight className="w-5 h-5 text-gray-400" />
              </Link>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
