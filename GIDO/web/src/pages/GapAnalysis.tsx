import { Link } from 'react-router-dom';
import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Cell, ReferenceLine } from 'recharts';
import { Header } from '../components/layout/Header';
import { useGap } from '../hooks/useGap';
import clsx from 'clsx';

export function GapAnalysis() {
  const { data, isLoading, error } = useGap();

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="Gap 분석" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="Gap 분석" />
        <div className="flex items-center justify-center h-96 text-red-500">
          Gap 분석 결과를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const getBarColor = (rate: number) => {
    if (rate >= 90) return '#22c55e';
    if (rate >= 70) return '#eab308';
    return '#ef4444';
  };

  const chartData = data.specs.map(spec => ({
    name: spec.id,
    rate: spec.match_rate,
    color: getBarColor(spec.match_rate),
  }));

  return (
    <div className="h-full">
      <Header title="Gap 분석" />

      <div className="p-6 space-y-6">
        {/* 전체 현황 */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="p-4 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">전체 매치율</p>
            <p className={clsx(
              'text-3xl font-bold',
              data.overall_rate >= 90 ? 'text-green-600' :
              data.overall_rate >= 70 ? 'text-yellow-600' : 'text-red-600'
            )}>
              {data.overall_rate.toFixed(1)}%
            </p>
          </div>
          <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-xl border border-green-200 dark:border-green-800">
            <p className="text-sm text-green-600 dark:text-green-400">완료 (≥90%)</p>
            <p className="text-2xl font-bold text-green-700 dark:text-green-300">
              {data.status.complete}
            </p>
          </div>
          <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 rounded-xl border border-yellow-200 dark:border-yellow-800">
            <p className="text-sm text-yellow-600 dark:text-yellow-400">부분 (70-89%)</p>
            <p className="text-2xl font-bold text-yellow-700 dark:text-yellow-300">
              {data.status.partial}
            </p>
          </div>
          <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-xl border border-red-200 dark:border-red-800">
            <p className="text-sm text-red-600 dark:text-red-400">개선 필요 (&lt;70%)</p>
            <p className="text-2xl font-bold text-red-700 dark:text-red-300">
              {data.status.needs_work}
            </p>
          </div>
        </div>

        {/* 스펙별 매치율 차트 */}
        <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            스펙별 매치율
          </h3>
          <ResponsiveContainer width="100%" height={300}>
            <BarChart data={chartData} layout="vertical">
              <CartesianGrid strokeDasharray="3 3" stroke="#374151" />
              <XAxis type="number" domain={[0, 100]} stroke="#9ca3af" />
              <YAxis type="category" dataKey="name" stroke="#9ca3af" width={120} tick={{ fontSize: 12 }} />
              <Tooltip
                contentStyle={{
                  backgroundColor: '#1f2937',
                  border: 'none',
                  borderRadius: '8px',
                  color: 'white',
                }}
                formatter={(value) => [`${Number(value).toFixed(1)}%`, '매치율']}
              />
              <ReferenceLine x={90} stroke="#22c55e" strokeDasharray="3 3" label={{ value: '90%', fill: '#22c55e' }} />
              <ReferenceLine x={70} stroke="#eab308" strokeDasharray="3 3" label={{ value: '70%', fill: '#eab308' }} />
              <Bar dataKey="rate" radius={[0, 4, 4, 0]}>
                {chartData.map((entry, index) => (
                  <Cell key={`cell-${index}`} fill={entry.color} />
                ))}
              </Bar>
            </BarChart>
          </ResponsiveContainer>
        </div>

        {/* 스펙별 상세 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="p-4 border-b border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              스펙별 상세
            </h3>
          </div>
          <div className="divide-y divide-gray-200 dark:divide-gray-700">
            {data.specs.map((spec) => (
              <div key={spec.id} className="p-4">
                <div className="flex items-center justify-between mb-2">
                  <Link
                    to={`/specs/${spec.id}`}
                    className="font-medium text-blue-600 dark:text-blue-400 hover:underline"
                  >
                    {spec.title}
                  </Link>
                  <span className={clsx(
                    'px-2 py-1 rounded text-sm font-bold',
                    spec.match_rate >= 90 ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-300' :
                    spec.match_rate >= 70 ? 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-300' :
                    'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300'
                  )}>
                    {spec.match_rate.toFixed(1)}%
                  </span>
                </div>
                <div className="h-2 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden mb-2">
                  <div
                    className={clsx(
                      'h-full rounded-full transition-all',
                      spec.match_rate >= 90 ? 'bg-green-500' :
                      spec.match_rate >= 70 ? 'bg-yellow-500' : 'bg-red-500'
                    )}
                    style={{ width: `${spec.match_rate}%` }}
                  />
                </div>
                <p className="text-sm text-gray-500 dark:text-gray-400">
                  {spec.implemented} / {spec.total} 구현됨
                  {spec.missing_requirements.length > 0 && (
                    <span className="ml-2 text-red-500">
                      ({spec.missing_requirements.length}개 누락)
                    </span>
                  )}
                </p>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
