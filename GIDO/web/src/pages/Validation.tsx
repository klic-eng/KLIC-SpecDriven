import { CheckCircle, XCircle, AlertTriangle } from 'lucide-react';
import { PieChart, Pie, Cell, ResponsiveContainer, Legend, Tooltip } from 'recharts';
import { Header } from '../components/layout/Header';
import { useValidation } from '../hooks/useValidation';
import clsx from 'clsx';

export function Validation() {
  const { data, isLoading, error } = useValidation();

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="스펙 검증" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="스펙 검증" />
        <div className="flex items-center justify-center h-96 text-red-500">
          검증 결과를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const rfcChartData = [
    { name: 'MUST', value: data.rfc2119_stats.must, color: '#ef4444' },
    { name: 'SHALL', value: data.rfc2119_stats.shall, color: '#f97316' },
    { name: 'SHOULD', value: data.rfc2119_stats.should, color: '#eab308' },
    { name: 'MAY', value: data.rfc2119_stats.may, color: '#22c55e' },
  ].filter(d => d.value > 0);

  return (
    <div className="h-full">
      <Header title="스펙 검증" />

      <div className="p-6 space-y-6">
        {/* 요약 통계 */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="p-4 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">총 스펙</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {data.status.total_specs}
            </p>
          </div>
          <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-xl border border-green-200 dark:border-green-800">
            <p className="text-sm text-green-600 dark:text-green-400">유효</p>
            <p className="text-2xl font-bold text-green-700 dark:text-green-300">
              {data.status.valid_specs}
            </p>
          </div>
          <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-xl border border-red-200 dark:border-red-800">
            <p className="text-sm text-red-600 dark:text-red-400">에러</p>
            <p className="text-2xl font-bold text-red-700 dark:text-red-300">
              {data.status.errors}
            </p>
          </div>
          <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 rounded-xl border border-yellow-200 dark:border-yellow-800">
            <p className="text-sm text-yellow-600 dark:text-yellow-400">경고</p>
            <p className="text-2xl font-bold text-yellow-700 dark:text-yellow-300">
              {data.status.warnings}
            </p>
          </div>
        </div>

        {/* RFC 2119 통계 */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
              RFC 2119 키워드 분포
            </h3>
            {rfcChartData.length > 0 ? (
              <ResponsiveContainer width="100%" height={250}>
                <PieChart>
                  <Pie
                    data={rfcChartData}
                    cx="50%"
                    cy="50%"
                    innerRadius={60}
                    outerRadius={90}
                    paddingAngle={2}
                    dataKey="value"
                  >
                    {rfcChartData.map((entry, index) => (
                      <Cell key={`cell-${index}`} fill={entry.color} />
                    ))}
                  </Pie>
                  <Tooltip />
                  <Legend />
                </PieChart>
              </ResponsiveContainer>
            ) : (
              <p className="text-center py-8 text-gray-500">키워드가 없습니다</p>
            )}
          </div>

          <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
              키워드 상세
            </h3>
            <div className="space-y-3">
              <div className="flex justify-between items-center">
                <span className="text-gray-600 dark:text-gray-400">MUST</span>
                <span className="font-mono font-bold text-red-600">{data.rfc2119_stats.must}</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-gray-600 dark:text-gray-400">SHALL</span>
                <span className="font-mono font-bold text-orange-600">{data.rfc2119_stats.shall}</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-gray-600 dark:text-gray-400">SHOULD</span>
                <span className="font-mono font-bold text-yellow-600">{data.rfc2119_stats.should}</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-gray-600 dark:text-gray-400">MAY</span>
                <span className="font-mono font-bold text-green-600">{data.rfc2119_stats.may}</span>
              </div>
              <div className="flex justify-between items-center">
                <span className="text-gray-600 dark:text-gray-400">MUST NOT</span>
                <span className="font-mono font-bold text-red-800">{data.rfc2119_stats.must_not}</span>
              </div>
            </div>
          </div>
        </div>

        {/* 스펙별 검증 결과 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="p-4 border-b border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              스펙별 검증 결과
            </h3>
          </div>
          <div className="divide-y divide-gray-200 dark:divide-gray-700">
            {data.specs.map((spec) => (
              <div key={spec.id} className="p-4 flex items-center justify-between">
                <div className="flex items-center gap-3">
                  {spec.valid ? (
                    <CheckCircle className="w-5 h-5 text-green-500" />
                  ) : (
                    <XCircle className="w-5 h-5 text-red-500" />
                  )}
                  <div>
                    <p className="font-medium text-gray-900 dark:text-gray-100">
                      {spec.title}
                    </p>
                    <p className="text-sm text-gray-500 dark:text-gray-400">
                      {spec.id}
                    </p>
                  </div>
                </div>
                <div className="flex items-center gap-4">
                  {spec.errors.length > 0 && (
                    <span className="flex items-center gap-1 text-red-600 dark:text-red-400">
                      <XCircle className="w-4 h-4" />
                      {spec.errors.length}
                    </span>
                  )}
                  {spec.warnings.length > 0 && (
                    <span className="flex items-center gap-1 text-yellow-600 dark:text-yellow-400">
                      <AlertTriangle className="w-4 h-4" />
                      {spec.warnings.length}
                    </span>
                  )}
                  <span className={clsx(
                    'px-2 py-1 rounded text-sm font-medium',
                    spec.valid
                      ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-300'
                      : 'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300'
                  )}>
                    {spec.valid ? '유효' : '오류'}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
